#!/bin/sh
# Checks, on an installed computer, that the chip opened the disk at this start the way Trindle sets it up.
set -u

most=4
cap=5472696e646c653a20746865206469736b206973206f70656e206e6f772e0a00
legacy=0x1807472
marks=0x1820000
fails=0

pass() { echo "PASS $1"; }
fail() { echo "FAIL $1"; fails=$((fails + 1)); }
said() { if [ "$?" = 0 ]; then pass "$1"; else fail "$1"; fi; }

bytes() {
    h=$1
    while [ -n "$h" ]; do
        b=${h%"${h#??}"}
        h=${h#??}
        printf "\\$(printf %03o "0x$b")"
    done
}

if [ "$(id -u)" != 0 ]; then
    echo "FAIL run as root: the disk's header and the firmware's record are root's alone"
    exit 1
fi

[ -c /dev/tpmrm0 ]; said "chip present"

uuid=$(sed -n 's/.*UUID=\([0-9a-fA-F-]*\).*/\1/p' /etc/crypttab 2>/dev/null | head -n 1)
dev=/dev/disk/by-uuid/$uuid
[ -n "$uuid" ] && [ -b "$dev" ]; said "encrypted disk named in crypttab"

json=$(cryptsetup luksDump --dump-json-metadata "$dev" 2>/dev/null | tr -d ' \n')
kinds() { printf '%s' "$json" | grep -o "\"type\":\"$1\"" | wc -l; }
approvals=$(kinds trindle-tpm2-approval)
[ "$(kinds trindle-tpm2-key)" = 1 ]; said "one key for the chip's way (trindle-tpm2-key)"
[ "$approvals" -ge 1 ] && [ "$approvals" -le "$most" ]; said "approved starts: $approvals of at most $most (trindle-tpm2-approval)"
[ "$(kinds clevis)" = 0 ] && [ "$(kinds trindle-tpm2-pin)" = 0 ]; said "older chip keys tidied (clevis, trindle-tpm2-pin)"

[ "$(head -n 1 /run/trindle-chip-opened 2>/dev/null)" = "$uuid" ]; said "this start opened by the chip (/run/trindle-chip-opened)"

state=$(sed -n 2p /run/trindle-chip-state 2>/dev/null)
[ "$state" = new ] || [ "$state" = new-pin ]; said "chip's way noted for Settings: $state (/run/trindle-chip-state)"
if [ "$state" = new-pin ]; then
    if [ "$(kinds trindle-tpm2-code)" = 1 ]; then pass "phone code set (trindle-tpm2-code)"; else echo "INFO no phone code set yet (Settings, Hardware, Phone code)"; fi
fi
[ "$(cat /run/trindle-chip-said 2>/dev/null)" != changed ]; said "no start-up file changed outside an update (/run/trindle-chip-said)"

[ -e /run/trindle-chip-closed ]; said "chip closed after the disk opened (/run/trindle-chip-closed)"
replay=$(tpm2_eventlog /sys/kernel/security/tpm0/binary_bios_measurements 2>/dev/null \
    | awk '/^pcrs:/ { p = 1 } p && /^  sha256:/ { s = 1; next } s && /^  [a-z]/ { s = 0 } s && $1 == "9" { sub(/^0x/, "", $3); print $3 }')
want=$( { bytes "$replay"; bytes "$cap"; } | sha256sum | cut -d ' ' -f 1)
have=$(tr -d '\n' < /sys/class/tpm/tpm0/pcr-sha256/9 2>/dev/null | tr 'A-F' 'a-f')
[ -n "$replay" ] && [ "$have" = "$want" ]; said "PCR 9 is the start's own value closed with Trindle's value"

place() { printf %s "$1" | tr A-F a-f | sha256sum | cut -c1-4; }
named=$(printf '%s' "$json" | grep -o '"counter":[0-9]*' | head -n 1 | cut -d : -f 2)
if [ -n "$named" ]; then counter=$(printf '%#x' "$named"); else counter=$legacy; fi
moved=$(printf '%#x' $((marks + 0x$(place "$uuid"))))
tpm2_nvreadpublic "$counter" 2>/dev/null | grep -q .; said "chip's counter present ($counter)"
if tpm2_nvreadpublic "$moved" 2>/dev/null | grep -q .; then pass "disk's mark that its move is finished present ($moved)"; else echo "INFO no move from the older way on this disk ($moved)"; fi

key=/swap/trindle-boot/sign.key
[ -f "$key" ] && [ ! -L "$key" ] && [ "$(stat -c %u:%a "$key")" = 0:600 ]; said "approving key root's alone ($key)"
[ -s /swap/trindle-boot/record ]; said "record of the start-up files kept (/swap/trindle-boot/record)"

[ "$(systemctl is-active trindle-chip-start.service 2>/dev/null)" = active ]; said "after-start step ran (trindle-chip-start.service)"
[ -f /etc/apt/apt.conf.d/80trindle-chip ]; said "update steps in place (/etc/apt/apt.conf.d/80trindle-chip)"
lsinitramfs "/boot/initrd.img-$(uname -r)" 2>/dev/null | grep -q "scripts/local-premount/trindle-chip-close"; said "start-up image closes the chip (trindle-chip-close)"

if [ "$fails" = 0 ]; then echo "All checks passed"; else echo "$fails checks failed"; fi
exit "$fails"
