#!/usr/bin/env bash
# Build the Windows ZIP of HEAD in the local Windows test VM, without pushing anything.
#
#   packaging/fotofieber/build-windows-vm.sh           # build HEAD
#   packaging/fotofieber/build-windows-vm.sh --setup   # once: install git, the C++ tools and Rust in the VM
#
# Output: dist/windows-test/ (in the VM: Z:\windows-test). Not dist/fotofieber/: releases are built
# on GitHub (fetch-builds.sh), and publish.sh must never pick up a local build.
#
# Needs a libvirt VM (VM_NAME, default win11) with the QEMU guest agent, dist/ shared as drive Z:, and
# guest-run.sh from the windowsonlinux project (GUEST_RUN). The VM is started when it is off and left
# running; it is never reset or powered off.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
export VM_NAME="${VM_NAME:-win11}"
export LIBVIRT_DEFAULT_URI=qemu:///system
GUEST_RUN="${GUEST_RUN:-$ROOT/../windowsonlinux/scripts/guest-run.sh}"
STAGE="$ROOT/dist/windows-build"

[[ -x "$GUEST_RUN" ]] || { echo "error: no guest-run.sh at $GUEST_RUN (set GUEST_RUN)" >&2; exit 1; }

[[ "$(LC_ALL=C virsh domstate "$VM_NAME")" == "running" ]] || virsh start "$VM_NAME"
for _ in $(seq 60); do
  virsh qemu-agent-command "$VM_NAME" '{"execute":"guest-ping"}' >/dev/null 2>&1 && break
  sleep 5
done

# Run a script from the share in the guest, its output in C:\<name>.log; show the end of it.
guest() {
  local shell="$1" name="$2"; shift 2
  TIMEOUT="${TIMEOUT:-5400}" "$GUEST_RUN" --ps \
    "& '$shell' -NoProfile -ExecutionPolicy Bypass -File Z:\\windows-build\\$name.ps1 $* *> C:\\$name.log; \$c=\$LASTEXITCODE; Get-Content C:\\$name.log -Tail 30; exit \$c"
}

mkdir -p "$STAGE"
if [[ "${1:-}" == "--setup" ]]; then
  cp "$ROOT/packaging/fotofieber/windows-vm-setup.ps1" "$STAGE/"
  guest powershell.exe windows-vm-setup
  exit
fi

# The VM and a test run together can exhaust the memory (one GPU test takes most of it).
if pgrep -x cargo >/dev/null; then
  echo "error: cargo is running here; wait for it" >&2
  exit 1
fi
[[ -z "$(git -C "$ROOT" status --porcelain)" ]] || echo "note: uncommitted changes are not built" >&2
commit="$(git -C "$ROOT" rev-parse HEAD)"
git -C "$ROOT" bundle create -q "$STAGE/source.bundle" HEAD
cp "$ROOT/packaging/fotofieber/windows-vm-build.ps1" "$STAGE/"
start=$SECONDS
guest 'C:\Program Files\PowerShell\7\pwsh.exe' windows-vm-build -Commit "$commit"
echo "==> built $commit in $(((SECONDS - start) / 60)) min $(((SECONDS - start) % 60)) s: $ROOT/dist/windows-test/"
