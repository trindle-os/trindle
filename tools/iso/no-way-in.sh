#!/bin/sh
# The finished system of a released image holds no way in over the network.
set -eu
root=${1:?which system folder}
[ -d "$root/etc" ] || { echo "$root is not a system folder" >&2; exit 2; }
found=$(cd "$root" && {
    ls var/lib/dpkg/info/openssh-server.list var/lib/dpkg/info/dropbear*.list var/lib/dpkg/info/tinysshd*.list 2>/dev/null || true
    find etc/systemd usr/lib/systemd \( -name 'ssh.service' -o -name 'ssh@.service' -o -name 'sshd*.service' -o -name 'ssh.socket' \
        -o -name 'dropbear*' -o -name 'tinysshd*' \) 2>/dev/null || true
    find etc home root opt srv usr/local var/lib \( -path '*/.ssh/authorized_keys*' -o -name 'id_*' ! -name '*.pub' -path '*/.ssh/*' \
        -o -name 'id_rsa' -o -name 'id_dsa' -o -name 'id_ecdsa' -o -name 'id_ed25519' -o -name '*_host_*key' -o -path '*/tinyssh/*.sk' \) 2>/dev/null || true
    find root/.ssh -mindepth 1 2>/dev/null || true
})
[ -z "$found" ] || { echo "a way in over the network is in the image, so it is not built:" >&2; echo "$found" | sort -u >&2; exit 1; }
