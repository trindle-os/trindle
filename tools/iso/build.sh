#!/bin/sh
# Build the Trindle installation image.
set -eu

here=$(cd "$(dirname "$0")/../.." && pwd)
prog="$here/target/release/trindle"
icon_sets="trindle-circle-icon-theme trindle-square-icon-theme trindle-cursor-theme"
own_packages="$icon_sets trindle-folders trindle-help trindle-welcome trindle-toolkit-lang trindle-reporting trindle-voice trindle-keyboard"
own_list=${TRINDLE_OWN_DEBS:-}

[ "$(id -u)" -eq 0 ] || { echo "run this as root" >&2; exit 1; }
[ -x "$prog" ] || { echo "build the program first: cargo build --release" >&2; exit 1; }
case $own_list in /*) ;; *) echo "set TRINDLE_OWN_DEBS to the full path of the list of Trindle's own packages" >&2; exit 1 ;; esac
command -v lb >/dev/null || { echo "install live-build first" >&2; exit 1; }

private=${TRINDLE_ISO_PRIVATE:-}
tag=
volume=Trindle
if [ -n "$private" ]; then
    case $(basename "$private") in *.deb) ;; *) echo "TRINDLE_ISO_PRIVATE must name a .deb" >&2; exit 1 ;; esac
    dpkg-deb -f "$private" Package >/dev/null 2>&1 || { echo "$private is not a package" >&2; exit 1; }
    [ "${TRINDLE_ISO_TEST:-}" != yes ] || { echo "TRINDLE_ISO_PRIVATE and TRINDLE_ISO_TEST both open port 22; choose one" >&2; exit 1; }
    tag=-PRIVATE
    volume="Trindle PRIVATE"
fi

work=${1:-$(mktemp -d /var/tmp/trindle-iso.XXXXXX)}
if [ -L "$work" ] || { [ -e "$work" ] && [ ! -O "$work" ]; }; then
    echo "$work is a link or another account's: name a folder of the build's own" >&2
    exit 1
fi
mkdir -p "$work"
chmod 755 "$work"
cd "$work"
lb clean --purge >/dev/null 2>&1 || true
rm -rf config

lb config \
    --distribution trixie \
    --archive-areas "main non-free non-free-firmware" \
    --apt-source-archives false \
    --binary-images iso-hybrid \
    --debian-installer none \
    --apt-recommends false \
    --apt-options "--yes -o Dpkg::Options::=--force-confold -o Dpkg::Options::=--force-confdef" \
    --apt-indices false \
    --memtest none \
    --firmware-chroot false \
    --updates true \
    --security true \
    --iso-application "Trindle" \
    --iso-publisher "Trindle; https://trindle.org" \
    --iso-volume "$volume" \
    --bootappend-live "boot=live components quiet splash loglevel=3 vt.global_cursor_default=0 username=trindle user-fullname=Trindle hostname=trindle"

cp -r "$here/tools/iso/config/." config/
cp "$here/share/iso/splash.png" config/trindle-splash.png

mkdir -p config/archives
src="$here/system/apt/trindle-backports.sources"
printf 'deb %s %s %s\n' \
    "$(sed -n 's/^URIs: //p' "$src")" "$(sed -n 's/^Suites: //p' "$src")" "$(sed -n 's/^Components: //p' "$src")" \
    > config/archives/trindle-backports.list.chroot
cp "$here/system/apt/trindle-backports.pref" config/archives/trindle-image-backports.pref.chroot
sed -e 's/#.*//' "$here/system/apt/hardware-packages.txt" | tr -s ' \t' '\n\n' | sed '/^$/d' \
    > config/package-lists/hardware.list.chroot

mkdir -p config/includes.chroot/opt/trindle/debs
sh "$here/tools/iso/own-debs.sh" "$own_list" config/includes.chroot/opt/trindle/debs $own_packages

main_deb=${TRINDLE_DEB:-$(ls -1 "$here"/target/deb/trindle_*_amd64.deb 2>/dev/null | sort -V | tail -1)}
[ -f "$main_deb" ] || { echo "build the Trindle package first: sh tools/build.sh, then sh tools/deb/build.sh (or set TRINDLE_DEB)" >&2; exit 1; }
. "$here/tools/release/build-number.sh"
cargo_version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
deb_version=$(dpkg-deb -f "$main_deb" Version)
case ${deb_version#1:} in
    "$cargo_version~build$TRINDLE_BUILD") test_package=yes ;;
    "$cargo_version") test_package=no ;;
    *) echo "$main_deb is version $deb_version, not $cargo_version or $cargo_version~build$TRINDLE_BUILD: build it with this build number" >&2; exit 1 ;;
esac
if [ "${TRINDLE_ISO_TEST:-}" = yes ] && [ "$test_package" = no ]; then
    echo "a test image needs a test package; $main_deb is the release $deb_version" >&2; exit 1
fi
cp "$main_deb" config/includes.chroot/opt/trindle/debs/

voice_files=${TRINDLE_VOICE_FILES:-$here/target/voice-files}
voice_sums=${TRINDLE_VOICE_SUMS:-$here/../trindle-voice/SHA256SUMS}
[ -f "$voice_sums" ] || { echo "no checksums for the voice files at $voice_sums" >&2; exit 1; }
[ -f "$here/tools/iso/voice-files.txt" ] || { echo "no tools/iso/voice-files.txt: the addresses of the voice files" >&2; exit 1; }
mkdir -p "$voice_files"
while IFS="$(printf '\t')" read -r file address; do
    [ -n "$file" ] || continue
    want=$(awk -v f="$file" '$2 == f { print $1 }' "$voice_sums")
    [ -n "$want" ] || { echo "$file is not in $voice_sums" >&2; exit 1; }
    have=$(sha256sum "$voice_files/$file" 2>/dev/null | cut -d' ' -f1 || true)
    if [ "$have" != "$want" ]; then
        curl -fL --retry 3 -o "$voice_files/$file.part" "$address"
        mv "$voice_files/$file.part" "$voice_files/$file"
    fi
done < "$here/tools/iso/voice-files.txt"
(cd "$voice_files" && sha256sum -c "$voice_sums" >/dev/null) || { echo "the voice files do not match their checksums" >&2; exit 1; }
mkdir -p config/includes.chroot/usr/share/trindle-voice
cp "$voice_files"/supertonic-* config/includes.chroot/usr/share/trindle-voice/

if [ "${TRINDLE_ISO_TEST:-}" = yes ] && [ -f "${TRINDLE_TEST_KEY:-}" ]; then
    sh "$here/tools/iso/test-way-in.sh" config "$TRINDLE_TEST_KEY"
    echo "NOTE: this image has a test way in over the network. Do not publish it."
fi

if [ -n "$private" ]; then
    cp "$private" config/includes.chroot/opt/trindle/debs/
    basename "$private" > config/private-package
    echo "NOTE: this is a PRIVATE image. Never publish it."
fi

if [ "${TRINDLE_ISO_TEST:-}" != yes ]; then
    if [ -e config/hooks/normal/0400-test-ssh.hook.chroot ] \
        || [ -e config/includes.chroot/opt/trindle/test-key ] \
        || [ -e config/package-lists/test.list.chroot ]; then
        echo "testing parts are still in $work/config; not building" >&2
        exit 1
    fi
fi
if [ -z "$private" ] && [ -e config/private-package ]; then
    echo "a private package is still in $work/config but this is not a PRIVATE image; not building" >&2
    exit 1
fi

lb build

[ "${TRINDLE_ISO_TEST:-}" = yes ] || sh "$here/tools/iso/no-way-in.sh" chroot
sh "$here/tools/iso/conffiles-present.sh" chroot

iso=$(ls -1 live-image-amd64.hybrid.iso 2>/dev/null || true)
[ -n "$iso" ] || { echo "no image was made" >&2; exit 1; }
name="trindle-$cargo_version-build$TRINDLE_BUILD-amd64$tag.iso"
mv "$iso" "$name"
sha256sum "$name" > SHA256SUMS
echo "Made $work/$name"
