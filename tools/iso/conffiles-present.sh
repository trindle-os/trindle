#!/bin/sh
# Every settings file an installed package owns is in the finished system.
set -eu
root=${1:?which system folder}
[ -f "$root/var/lib/dpkg/status" ] || { echo "$root is not a system folder" >&2; exit 2; }
missing=$(awk '/^Conffiles:/ { in_c = 1; next } /^[^ ]/ { in_c = 0 } in_c && $1 ~ /^\// && $3 != "obsolete" && $3 != "remove-on-upgrade" { print $1 }' \
    "$root/var/lib/dpkg/status" | while read -r f; do [ -e "$root$f" ] || [ -L "$root$f" ] || echo "$f"; done)
[ -z "$missing" ] || { echo "settings files of installed packages are missing, so the image is not built:" >&2; echo "$missing" >&2; exit 1; }
