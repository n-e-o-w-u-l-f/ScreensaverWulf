#!/bin/sh
set -eu
binary=${1:?Usage: package.sh binary output-directory}
output=${2:?Usage: package.sh binary output-directory}
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
prefix=/usr/local
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT HUP INT TERM
mkdir -p "$output"
install -d "$staging$prefix/bin" "$staging$prefix/share/licenses/screensaverwulf"
install -d "$staging$prefix/share/applications"
install -m 644 "$here/../screensaverwulf-configure.desktop" "$staging$prefix/share/applications/"
install -m 644 "$here"/../../assets/fonts/*-OFL.txt "$staging$prefix/share/licenses/screensaverwulf/"
install -m 755 "$binary" "$staging$prefix/bin/screensaverwulf"
install -m 644 "$here/../../LICENSE" "$staging$prefix/share/licenses/screensaverwulf/LICENSE"
sdl_version=$(pkg query '%v' sdl2)
cat > "$staging/manifest" <<MANIFEST
name: screensaverwulf
version: "0.2.0"
origin: misc/screensaverwulf
comment: "NeowulF animated screen saver"
desc: "Full-screen animation of the NeowulF wordmark."
maintainer: "ScreensaverWulf maintainers"
www: "https://github.com/n-e-o-w-u-l-f/ScreensaverWulf"
prefix: "$prefix"
abi: "$(pkg config ABI)"
licenses: [MIT]
deps: { sdl2: { origin: "devel/sdl20", version: "$sdl_version" } }
files: {
  "$prefix/bin/screensaverwulf": "-"
  "$prefix/share/applications/screensaverwulf-configure.desktop": "-"
  "$prefix/share/licenses/screensaverwulf/LICENSE": "-"
  "$prefix/share/licenses/screensaverwulf/barlowcondensed-OFL.txt": "-"
  "$prefix/share/licenses/screensaverwulf/ibmplexmono-OFL.txt": "-"
  "$prefix/share/licenses/screensaverwulf/unifrakturmaguntia-OFL.txt": "-"
}
MANIFEST
pkg create -M "$staging/manifest" -r "$staging" -o "$output"
