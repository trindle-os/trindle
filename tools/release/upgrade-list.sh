#!/bin/bash
# upgrade-list.sh DEBS [brought|chosen].
set -euo pipefail
export LC_ALL=C DEBIAN_FRONTEND=noninteractive
debs=${1:?the folder of new packages}
way=${2:-brought}
work=$(mktemp -d)
listed() { dpkg-query -W -f='${db:Status-Abbrev}\t${Package}\n' | awk -F'\t' '$1 ~ /^ii/ {print $2}' | sort; }
runtime=org.freedesktop.Platform//24.08
started() { su - "$person" -c "flatpak run --command=true $runtime" >/dev/null 2>&1 && echo yes || echo no; }
person=$(awk -F: '$3 >= 1000 && $3 < 65534 {print $1; exit}' /etc/passwd)

echo "WAY: $way"
echo "FROM: $(dpkg-query -W -f='${Version}' trindle)"
[ "$way" != chosen ] || apt-mark manual flatpak >/dev/null
app=none
if command -v flatpak >/dev/null && [ -n "$person" ]; then
    if su - "$person" -c "flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo && flatpak install --user -y --noninteractive flathub $runtime" >"$work/flatpak.log" 2>&1; then
        app=$(started)
    else
        app=not-fetched
    fi
fi
echo "APP STARTS BEFORE: $app"
listed > "$work/before"
apt-get -qq update
apt-get -y -q install "$debs"/*.deb >"$work/install.log" 2>&1 || { tail -5 "$work/install.log"; echo "UPGRADE: failed"; exit 1; }
echo "TO: $(dpkg-query -W -f='${Version}' trindle)"
for turn in FIRST SECOND; do
    listed > "$work/was"
    trindle-admin apt-upgrade-trindle >"$work/tidy-$turn.log" 2>&1 || { tail -5 "$work/tidy-$turn.log"; echo "TIDY $turn: failed"; exit 1; }
    listed > "$work/is"
    echo "GONE $turn: $(comm -23 "$work/was" "$work/is" | tr '\n' ' ')"
done
echo "GONE IN ALL: $(comm -23 "$work/before" "$work/is" | tr '\n' ' ')"
[ "$app" != yes ] || echo "APP STARTS AFTER: $(started)"
echo "FLATPAK: $(dpkg-query -W -f='${Version}' flatpak 2>/dev/null || echo gone)"
echo "LIST-DONE"
