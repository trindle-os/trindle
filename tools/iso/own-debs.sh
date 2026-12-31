#!/bin/sh
# own-debs.sh LIST INTO PACKAGE....
set -eu
list=$1
into=$2
shift 2
{ [ -f "$list" ] && [ ! -L "$list" ]; } || { echo "no list of Trindle's own packages at $list" >&2; exit 1; }
[ "$(wc -l < "$list")" -le 64 ] || { echo "$list is longer than any list of Trindle's own packages" >&2; exit 1; }
from=$(dirname "$list")
named=" "
found=" "
while read -r sum file commit extra || [ -n "${sum:-}" ]; do
    case $sum in ""|"#"*) continue ;; esac
    line="$sum $file ${commit:-}"
    [ -z "${extra:-}" ] || { echo "more than three fields: $line" >&2; exit 1; }
    case $sum in *[!0-9a-f]*) echo "not a sha256: $line" >&2; exit 1 ;; esac
    [ ${#sum} -eq 64 ] || { echo "not a sha256: $line" >&2; exit 1; }
    case $file in .*|*[!A-Za-z0-9.+~_-]*) echo "not a package file name: $line" >&2; exit 1 ;; *.deb) ;; *) echo "not a package file name: $line" >&2; exit 1 ;; esac
    case ${commit:-} in -) ;; ""|*[!0-9a-f]*) echo "not a commit: $line" >&2; exit 1 ;; *) [ ${#commit} -ge 7 ] && [ ${#commit} -le 40 ] || { echo "not a commit: $line" >&2; exit 1; } ;; esac
    case $named in *" $file "*) echo "$file is named twice" >&2; exit 1 ;; esac
    named="$named$file "
    { [ -f "$from/$file" ] && [ ! -L "$from/$file" ]; } || { echo "$file is missing from $from" >&2; exit 1; }
    cp "$from/$file" "$into/$file"
    have=$(sha256sum < "$into/$file" | cut -c1-64)
    [ "$have" = "$sum" ] || { rm -f "$into/$file"; echo "$file is not the package listed: its sha256 is $have" >&2; exit 1; }
    package=$(dpkg-deb -f "$into/$file" Package)
    case $file in "${package}_"*) ;; *) echo "$file holds the package $package" >&2; exit 1 ;; esac
    case " $* " in *" $package "*) ;; *) echo "$package is not one of Trindle's own packages" >&2; exit 1 ;; esac
    case $found in *" $package "*) echo "$package is named twice" >&2; exit 1 ;; esac
    found="$found$package "
    echo "own package: $file from ${commit}"
done < "$list"
for package in "$@"; do
    case $found in *" $package "*) ;; *) echo "$package is not in $list" >&2; exit 1 ;; esac
done
for deb in "$from"/*.deb; do
    [ -e "$deb" ] || [ -L "$deb" ] || continue
    case $named in *" ${deb##*/} "*) ;; *) echo "${deb##*/} is beside $list but not in it" >&2; exit 1 ;; esac
done
