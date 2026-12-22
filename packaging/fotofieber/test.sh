#!/usr/bin/env bash
# The test step of every merge and release (see publish.md): complete the test data, run
# `cargo xtask ci` and the checks of our own, and report what ran without checking anything.
#
#   packaging/fotofieber/test.sh [--offline]
#
# --offline skips the downloads. Needs the network only for files that are not there yet; the
# first run fetches about 14 GB into the gitignored corpus/.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$root"
command -v cargo >/dev/null || . "$HOME/.cargo/env"

offline=0
[ "${1:-}" = "--offline" ] && offline=1

# One GPU test allocates until the memory is full, which on an integrated GPU is system memory.
if command -v virsh >/dev/null && [ -n "$(virsh -c qemu:///system list --name 2>/dev/null | tr -d '[:space:]')" ]; then
  echo "test.sh: a virtual machine is running; shut it down first" >&2
  exit 1
fi
if pgrep -x cargo >/dev/null; then
  echo "test.sh: another cargo is running; wait for it" >&2
  exit 1
fi

# target/debug may be a link to a build drive; without the drive cargo's error is obscure.
if [ -L target/debug ] && [ ! -d target/debug ]; then
  echo "test.sh: target/debug points to $(readlink target/debug), which is missing; is the build drive mounted?" >&2
  exit 1
fi
# Incremental state grew to hundreds of GB and does not help a full run after a merge.
export CARGO_INCREMENTAL=0
# Old dependency builds still pile up.
debug_gb=$(du -sBG target/debug/ 2>/dev/null | cut -dG -f1 || true)
if [ "${debug_gb:-0}" -gt 1000 ]; then
  echo "test.sh: target/debug holds ${debug_gb} GB; consider emptying it" >&2
fi

# UI number-field tests expect a dot as the decimal separator.
export LC_ALL=C
fonts="$root/target/fotofieber/craft-fonts"
if [ -z "${CRAFT_FONTS_DIR:-}" ] && [ -d "$fonts" ]; then export CRAFT_FONTS_DIR="$fonts"; fi

# The face detector, from the address and checksum the app itself pins.
known=crates/faces/src/known.rs
yunet_url=$(grep -oE 'https://github\.com/opencv/opencv_zoo/raw/[^"]*yunet[^"]*\.onnx' "$known" | head -1)
yunet_sha=$(sed -n 's/^pub const YUNET_SHA256: &str = "\([0-9a-f]*\)";$/\1/p' "$known")
yunet="$root/corpus/models/$(basename "$yunet_url")"

if [ "$offline" = 0 ]; then
  cargo xtask corpus --download
  if ! echo "$yunet_sha  $yunet" | sha256sum --check --status 2>/dev/null; then
    mkdir -p "$(dirname "$yunet")"
    curl -fsSL -o "$yunet" "$yunet_url"
    echo "$yunet_sha  $yunet" | sha256sum --check --status || { rm -f "$yunet"; echo "test.sh: wrong checksum for $yunet_url" >&2; exit 1; }
  fi

  # Test data `cargo xtask corpus` does not fetch: one more CC0 raw (raw.pixls.us) and PngSuite
  # (free for any use, see PngSuite.LICENSE in the archive).
  fetch() { # file url sha256
    echo "$3  $1" | sha256sum --check --status 2>/dev/null && return
    mkdir -p "$(dirname "$1")"
    curl -fsSL -o "$1" "$2"
    echo "$3  $1" | sha256sum --check --status || { rm -f "$1"; echo "test.sh: wrong checksum for $2" >&2; exit 1; }
  }
  fetch "$root/corpus/raw/kodak-dcs520c.tif" \
    'https://raw.pixls.us/getfile.php/2573/nice/Kodak%20-%20DCS520C%20-%2012bit%20%283:2%29.TIF' \
    d95e983bea9cf13f356e49b0f59629306bc7a51882ff20766c74ccff5f007d69
  fetch "$root/corpus/downloads/pngsuite.tgz" http://www.schaik.com/pngsuite/PngSuite-2017jul19.tgz \
    0294b244c95a8342c01b00010cf34abdcabc7c6a34fd0fe1bd963917537bfdc8
  mkdir -p "$root/corpus/pngsuite"
  tar -xzf "$root/corpus/downloads/pngsuite.tgz" -C "$root/corpus/pngsuite"
fi

# corpus/images: the CC0 JPEGs of the pinned ColorChecker set, and copies of one in other formats.
jpegs="$root/corpus/d750-colorchecker/images"
if [ -d "$jpegs" ]; then
  mkdir -p "$root/corpus/images"
  cp "$jpegs"/*.jpg "$root/corpus/images/"
  python3 -I - "$jpegs/indoor-lightroom.jpg" "$root/corpus/images" <<'PY' || echo "test.sh: no format variants in corpus/images (needs Pillow)" >&2
import sys
from PIL import Image

im = Image.open(sys.argv[1])
im.thumbnail((1200, 1200))
out = sys.argv[2] + "/variant-"
im.save(out + "progressive.jpg", progressive=True)
im.convert("L").save(out + "gray.jpg")
im.convert("CMYK").save(out + "cmyk.jpg")
im.save(out + "rgb.png")
im.convert("RGBA").save(out + "rgba.png")
im.convert("L").convert("I;16").save(out + "gray16.png")
im.save(out + "rgb.tif")
im.save(out + "lzw.tif", compression="tiff_lzw")
im.save(out + "deflate.tif", compression="tiff_adobe_deflate")
im.save(out + "lossy.webp")
im.save(out + "lossless.webp", lossless=True)
im.save(out + "still.gif")
im.save(out + "rgb.bmp")
PY
fi
[ -f "$yunet" ] && export LC_YUNET_MODEL="$yunet"
# SAM 3 (AI masks) is Meta's gated model: installed once by hand with tools/install-sam3.sh.
# Only its own CPU step below gets the model: the tests comparing SAM 3 on the GPU with the CPU
# hang an Intel Iris Xe (kernel "GPU HANG"), so they stay skipped.
sam3="${LIGHTCRAFT_SAM3_DIR:-${XDG_CONFIG_HOME:-$HOME/.config}/lightcraft/models/sam3}"
unset LIGHTCRAFT_SAM3_DIR

logs="$root/target/fotofieber/test"
mkdir -p "$logs"
problems=()

# Failures listed in this file are shown but are not a problem.
known="$root/packaging/fotofieber/known-test-failures.txt"
known_names=$(sed -n 's/^\([^# ][^ ]*\) .*/\1/p' "$known")

echo "== cargo xtask ci (log: $logs/ci.log)"
cargo xtask ci >"$logs/ci.log" 2>&1 || true
grep -E '^  (ok|FAIL) ' "$logs/ci.log" || problems+=("cargo xtask ci printed no summary")
grep -qE '^  (ok|FAIL) +test(:|$)' "$logs/ci.log" || problems+=("the tests did not run")
other_steps=$(grep -E '^  FAIL ' "$logs/ci.log" | grep -vE '^  FAIL +test:' || true)
[ -n "$other_steps" ] && problems+=("a ci step other than the tests failed")
all_failed=$(sed -n 's/^test \(.*\) \.\.\. FAILED$/\1/p' "$logs/ci.log" | sort -u)
new_failed=$(echo "$all_failed" | grep -vxF "$known_names" | grep . || true)
old_failed=$(echo "$all_failed" | grep -xF "$known_names" || true)
fixed=$(echo "$known_names" | grep -vxF "$all_failed" || true)
[ -n "$new_failed" ] && problems+=("new failed tests: $(echo "$new_failed" | tr '\n' ' ')")
# A test binary that crashed names no test.
grep -qE '^  FAIL +test:' "$logs/ci.log" && [ -z "$all_failed" ] && problems+=("the test step failed without naming a test")
grep -qE 'process didn.t exit successfully.*signal' "$logs/ci.log" && problems+=("a test binary was killed")

# ci stops at the first failing step, so these run on their own.
for check in parity layers assets roots wasm; do
  echo "== cargo xtask $check"
  cargo xtask "$check" >"$logs/$check.log" 2>&1 || problems+=("cargo xtask $check")
done

# ci runs without a memory limit, so this one test skips there; run it inside a limited scope.
if command -v systemd-run >/dev/null && systemd-run --user --scope -q true 2>/dev/null; then
  echo "== cgroup memory limit"
  cargo test -p lightcraft-engine --lib --no-run >"$logs/cgroup.log" 2>&1 || true
  if ! systemd-run --user --scope -q -p MemoryMax=8G cargo test -p lightcraft-engine --lib \
    total_ram_honours_the_cgroup_limit -- --nocapture >>"$logs/cgroup.log" 2>&1 ||
    ! grep -q 'total_ram_honours_the_cgroup_limit \.\.\. ok' "$logs/cgroup.log" ||
    grep -q 'no cgroup memory limit' "$logs/cgroup.log"; then
    problems+=("cgroup memory limit test")
  fi
else
  echo "== cgroup memory limit: not run, no systemd user scope"
fi

if [ -f "$sam3/model.safetensors" ]; then
  echo "== SAM 3 on the CPU"
  LIGHTCRAFT_SAM3_DIR="$sam3" cargo test -p lightcraft-segment --test it -- --nocapture >"$logs/sam3.log" 2>&1 ||
    problems+=("SAM 3 tests")
  grep -q 'SAM 3 not installed' "$logs/sam3.log" && problems+=("the SAM 3 tests did not find the model")
else
  echo "== SAM 3 on the CPU: not run, no model in $sam3"
fi

echo "== GPU renders match the CPU"
cargo test -p lightcraft-gpu --test it gpu_matches_cpu >"$logs/gpu.log" 2>&1 || problems+=("gpu_matches_cpu")

scans="$root/corpus/negatives-london"
if [ -d "$scans" ]; then
  echo "== Zap! on real scans"
  LC_ZAP_DIR="$scans" LC_ZAP_OUT="$logs/zap" \
    cargo test --release -p lightcraft-engine --lib zap_on_real_scans -- --ignored >"$logs/zap.log" 2>&1 || problems+=("Zap! on real scans")
else
  echo "== Zap! on real scans: not run, no corpus/negatives-london"
fi

echo
echo "== Result"
sed -n '/^Skipped tests:/,/^Report:/p' "$logs/ci.log"
echo "Known failures: $(echo "$old_failed" | grep -c . || true) (see $known)"
[ -n "$old_failed" ] && echo "$old_failed" | sed 's/^/  /'
[ -n "$fixed" ] && printf 'Listed as known but did not fail, check and remove: %s\n' $fixed
if [ ${#problems[@]} -gt 0 ]; then
  printf 'PROBLEM: %s\n' "${problems[@]}"
  exit 1
fi
echo "All checks passed apart from the known failures."
