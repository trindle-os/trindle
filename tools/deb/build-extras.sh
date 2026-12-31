#!/bin/sh
# Build the optional extras' packages, each beside the trindle package.
set -eu

here=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:?output folder}
version=${2:?Debian version}
arch=${3:?architecture}
file_version=${4:?version as written in the file name}
program=$here/target/release/trindle
[ -x "$program" ] || { echo "build the program first: sh tools/build.sh" >&2; exit 1; }

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

install -d "$stage/usr/bin" "$stage/usr/share/doc"
for name in $("$program" --extra-names); do
    ln -s /usr/lib/trindle/bin/trindle "$stage/usr/bin/$name"
done
[ -L "$stage/usr/bin/trindle-mcp" ] || { echo "the program names no trindle-mcp extra" >&2; exit 1; }
ln -s trindle "$stage/usr/share/doc/trindle-mcp"
mkdir -p "$stage/DEBIAN"
sed -e "s/@VERSION@/$version/g" -e "s/@ARCH@/$arch/" -e "s/@SIZE@/$(du -sk "$stage" | cut -f1)/" \
    "$here/tools/deb/control-mcp" > "$stage/DEBIAN/control"
install -m755 "$here/tools/deb/postrm-mcp" "$stage/DEBIAN/postrm"

mkdir -p "$out"
deb="$out/trindle-mcp_${file_version}_${arch}.deb"
dpkg-deb --root-owner-group --build "$stage" "$deb" >/dev/null
echo "$deb"
