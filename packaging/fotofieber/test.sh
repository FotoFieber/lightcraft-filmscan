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
fi
[ -f "$yunet" ] && export LC_YUNET_MODEL="$yunet"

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
