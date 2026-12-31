#!/bin/sh
# Build the trindle Debian package from this folder.
set -eu

here=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$here/target/deb}
. "$here/tools/release/build-number.sh"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
case $version in ''|*[!0-9.]*) echo "Cargo.toml's version is digits and dots only, such as 0.9.5, not '$version'" >&2; exit 1 ;; esac
[ "${TRINDLE_RELEASE:-}" = yes ] || version="$version~build$TRINDLE_BUILD"
epoch=1
arch=$(dpkg --print-architecture)
[ -n "$version" ] || { echo "no version in Cargo.toml" >&2; exit 1; }
[ -x "$here/target/release/trindle" ] || { echo "build the program first: sh tools/build.sh" >&2; exit 1; }

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

TRINDLE_DESTDIR="$stage" sh "$here/tools/system-files.sh" "$here/target/release/trindle"

doc="$stage/usr/share/doc/trindle"
mkdir -p "$doc"
sh "$here/tools/licences.sh" "$doc/THIRD-PARTY.txt" >/dev/null
install -m644 "$here/tools/deb/copyright" "$doc/copyright"
install -m644 "$here/share/licences/sounds-and-wallpapers.txt" "$doc/sounds-and-wallpapers.txt"
chmod 644 "$doc/THIRD-PARTY.txt"
printf 'trindle (%s) unstable; urgency=medium\n\n  * Version %s. Every change is in changelog.md.gz.\n\n -- Trindle <distro@trindle.org>  %s\n' \
    "$epoch:$version" "$version" "$(LC_ALL=C date -R -u -d "@$(stat -c %Y "$here/CHANGELOG.md")")" | gzip -9n > "$doc/changelog.gz"
gzip -9n < "$here/CHANGELOG.md" > "$doc/changelog.md.gz"
chmod 644 "$doc/changelog.gz" "$doc/changelog.md.gz"

first_apps="alacritty"
"$here/target/release/trindle" boxed --gather "$stage/usr/share/trindle/first-apps" $first_apps

size=$(du -sk "$stage" | cut -f1)
glibc=$(find "$stage/usr/lib/trindle/bin" -type f -exec objdump -T {} + | grep -o 'GLIBC_[0-9.]*' | cut -c7- | sort -uV | tail -n 1)
[ -n "$glibc" ] || { echo "no glibc version found in Trindle's programs" >&2; exit 1; }
depends="libc6 (>= $glibc), util-linux (>= 2.41), $(sed -e 's/#.*//' "$here/packages.txt" | tr -s ' \n' ' ' | sed 's/^ //; s/ $//; s/ /, /g')"
toolkit=$(sed -n '/^name = "trindle-toolkit"$/{n;s/^version = "\(.*\)"$/\1/p;q}' "$here/Cargo.lock" | sed 's/-/~/')
[ -n "$toolkit" ] || { echo "no trindle-toolkit version in Cargo.lock" >&2; exit 1; }
depends=$(echo "$depends" | sed "s/\(^\|, \)trindle-toolkit-lang\(,\|$\)/\1trindle-toolkit-lang (>= $toolkit)\2/")
case "$depends" in *"trindle-toolkit-lang (>= $toolkit)"*) ;; *) echo "packages.txt must name trindle-toolkit-lang" >&2; exit 1 ;; esac
icons=1.4.9
for set in circle square; do
    depends=$(echo "$depends" | sed "s/\(^\|, \)trindle-$set-icon-theme\(,\|$\)/\1trindle-$set-icon-theme (>= $icons)\2/")
done
case "$depends" in *"trindle-circle-icon-theme (>= $icons)"*"trindle-square-icon-theme (>= $icons)"*) ;; *) echo "packages.txt must name both Trindle icon sets" >&2; exit 1 ;; esac
case ", $depends," in *", trindle-cursor-theme,"*) ;; *) echo "packages.txt must name trindle-cursor-theme" >&2; exit 1 ;; esac
recommends=$(sed -e 's/#.*//' "$here/system/apt/hardware-packages.txt" | tr -s ' \n' ' ' | sed 's/^ //; s/ $//; s/ /, /g')
mkdir -p "$stage/DEBIAN"
sed -e "s/@VERSION@/$epoch:$version/" -e "s/@ARCH@/$arch/" -e "s/@SIZE@/$size/" -e "s/@DEPENDS@/$depends/" \
    -e "s/@RECOMMENDS@/$recommends/" \
    "$here/tools/deb/control" > "$stage/DEBIAN/control"
for f in preinst postinst prerm postrm; do
    install -m755 "$here/tools/deb/$f" "$stage/DEBIAN/$f"
done
(cd "$stage" && find etc -type f 2>/dev/null | sed 's|^|/|') > "$stage/DEBIAN/conffiles"

mkdir -p "$out"
deb="$out/trindle_${version}_${arch}.deb"
dpkg-deb --root-owner-group --build "$stage" "$deb" >/dev/null
echo "$deb"

sh "$here/tools/deb/build-extras.sh" "$out" "$epoch:$version" "$arch" "$version"
