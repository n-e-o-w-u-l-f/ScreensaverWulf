#!/bin/sh
set -eu
binary=${1:?Usage: package.sh binary output-directory}
output=${2:?Usage: package.sh binary output-directory}
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
prefix=${LOCALBASE:-/usr/pkg}
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT HUP INT TERM
mkdir -p "$output"
install -d "$staging$prefix/bin" "$staging$prefix/share/licenses/screensaverwulf"
install -m 755 "$binary" "$staging$prefix/bin/screensaverwulf"
install -m 644 "$here/../../LICENSE" "$staging$prefix/share/licenses/screensaverwulf/LICENSE"
printf '%s\n' '@name screensaverwulf-0.1.0' '@pkgdep SDL2>=2.0.0' \
  bin/screensaverwulf share/licenses/screensaverwulf/LICENSE > "$staging/PLIST"
printf '%s\n' 'NeowulF animated screen saver' > "$staging/DESCR"
printf '%s\n' "OPSYS=$(uname -s)" "OS_VERSION=$(uname -r)" "MACHINE_ARCH=$(uname -p)" > "$staging/BUILD_INFO"
pkg_create -B "$staging/BUILD_INFO" -c "$staging/DESCR" -d "$staging/DESCR" \
  -f "$staging/PLIST" -p "$staging$prefix" -I "$prefix" \
  "$output/screensaverwulf-0.1.0.tgz"
