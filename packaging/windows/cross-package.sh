#!/bin/bash
set -euo pipefail

arch="${1:?Use x64, x86, win7-x64 or win7-x86}"
output="${2:?Supply the output directory}"
root="$(cd -- "$(dirname -- "$0")/../.." && pwd)"
case "$arch" in
  x64|win7-x64) cpu=x86_64; msi_arch=x64; system=System64Folder; win64=yes; guid=66FB5B8E-6D7E-4C5B-AE39-368F1D842F59 ;;
  x86|win7-x86) cpu=i686; msi_arch=x86; system=SystemFolder; win64=no; guid=0D56761C-4CC4-4B10-8197-1BAA4C0E95D0 ;;
  *) printf 'Unsupported Windows architecture: %s\n' "$arch" >&2; exit 2 ;;
esac
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$stage/target}"

case "$arch" in
  win7-*)
    target="$cpu-win7-windows-gnu"
    rustup toolchain install nightly --profile minimal --component rust-src
    build=(cargo +nightly build -Z build-std=std,panic_abort)
    ;;
  *)
    target="$cpu-pc-windows-gnu"
    rustup target add "$target"
    build=(cargo build)
    ;;
esac
compiler="$cpu-w64-mingw32"
target_env="${target//-/_}"
export "CC_${target_env}=$compiler-gcc-posix"
export "CXX_${target_env}=$compiler-g++-posix"
export "CARGO_TARGET_${target_env^^}_LINKER=$compiler-gcc-posix"

"${build[@]}" --locked --release --manifest-path "$root/portable/Cargo.toml" --features windows-bundled --target "$target"
mkdir -p "$output"
output="$(cd -- "$output" && pwd)"
cp -- "$CARGO_TARGET_DIR/$target/release/screensaverwulf.exe" "$stage/ScreensaverWulf.scr"
cp -- "$root/LICENSE" "$root"/assets/fonts/*-OFL.txt "$stage/"
cp -- "$root/packaging/windows/ScreensaverWulf.wixl.wxs" "$stage/"
(
  cd -- "$stage"
  wixl -a "$msi_arch" -D "SystemDirectory=$system" -D "Win64=$win64" -D "SaverGuid=$guid" \
    -o "$output/ScreensaverWulf-$arch.msi" ScreensaverWulf.wixl.wxs
)
msiinfo suminfo "$output/ScreensaverWulf-$arch.msi"
msiinfo export "$output/ScreensaverWulf-$arch.msi" File
"$compiler-objdump" -p "$stage/ScreensaverWulf.scr" | sed -n '/Subsystem /p; /DLL Name:/p'
