#!/bin/bash
# Firmware skew check: every firmware file a driver of the pinned kernel asks for must be in the
# firmware folder, or be there under a lower API number (the drivers settle on the newest they find).
#   firmware-skew.sh [KERNEL [FIRMWARE_FOLDER]]   defaults: the running kernel, /lib/firmware
# Prints each missing file with its driver and stops with 1 if there are any, or with 2 if the kernel's drivers could not be read. Some are optional
# (old board files, SDIO parts): look at what is printed before calling it a fault.
set -euo pipefail
export LC_ALL=C
kernel=${1:-$(uname -r)}
dir=${2:-/lib/firmware}
modinfo=${MODINFO:-modinfo}
drivers="iwlwifi amdgpu i915 xe mt76 mt7921e mt7925e mt7996e rtw88_core rtw89core ath10k_core ath11k ath12k btusb btintel btmtk btrtl btbcm snd_sof_intel_hda_common"

has() {
    local f
    for f in "$dir/$1" "$dir/$1.zst" "$dir/$1.xz"; do
        [ -e "$f" ] && return 0
    done
    return 1
}

lower_api() {
    local stem=$1 api=$2 ext=$3 n
    for ((n = api - 1; n >= 1; n--)); do
        has "$stem$n$ext" && return 0
    done
    return 1
}

seen=0
missing=0
for drv in $drivers; do
    while IFS= read -r name; do
        seen=$((seen + 1))
        case $name in ''|*'*'*) continue ;; esac
        has "$name" && continue
        if [[ $name =~ ^(.*-)([0-9]+)(\.[a-z]+)$ ]] && lower_api "${BASH_REMATCH[1]}" "${BASH_REMATCH[2]}" "${BASH_REMATCH[3]}"; then
            continue
        fi
        echo "$drv: $name"
        missing=1
    done < <("$modinfo" -k "$kernel" -F firmware "$drv" 2>/dev/null || true)
done
if [ "$seen" -eq 0 ]; then
    echo "firmware-skew: no firmware names read for kernel $kernel" >&2
    exit 2
fi
exit "$missing"
