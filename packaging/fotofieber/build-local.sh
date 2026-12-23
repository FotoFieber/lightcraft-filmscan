#!/usr/bin/env bash
# The local release build, complete: HEIC/HEIF and the embedded fonts are off in a plain
# `cargo build --release`, which then fails on HEIC photos and shows boxes for Chinese and Japanese.
#
#   packaging/fotofieber/build-local.sh DIR     builds and puts `lightcraft` into DIR
#
# DIR also gets an empty .rustc_info.json: it marks a development build, which the app's own
# updater never replaces with an official release. Use a folder of its own for DIR.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
dir=${1:?usage: build-local.sh DIR}
cd "$root"
command -v cargo >/dev/null || . "$HOME/.cargo/env"

export CARGO_INCREMENTAL=0 CRAFT_FONTS_REQUIRED=1
export CRAFT_FONTS_DIR="${CRAFT_FONTS_DIR:-$root/target/fotofieber/craft-fonts}"
cargo build --release --locked -p lightcraft -p lightcraft-cli --features lightcraft/heif,lightcraft-cli/heif

mkdir -p "$dir"
dir=$(cd "$dir" && pwd)
if pgrep -f "^$dir/lightcraft( |$)" >/dev/null; then
  echo "build-local.sh: $dir/lightcraft is running; close it and run this again" >&2
  exit 1
fi
strip -o "$dir/lightcraft.new" "${CARGO_TARGET_DIR:-$root/target}/release/lightcraft"
touch "$dir/.rustc_info.json"
mv "$dir/lightcraft.new" "$dir/lightcraft"
"$dir/lightcraft" --version
