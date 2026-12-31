#!/bin/sh
# Testing only.
set -eu
config=${1:?which live-build config folder}
key=${2:?which public key}
echo "openssh-server" > "$config/package-lists/test.list.chroot"
install -Dm600 "$key" "$config/includes.chroot/opt/trindle/test-key"
cat > "$config/hooks/normal/0400-test-ssh.hook.chroot" <<'HOOK'
#!/bin/sh
set -e
install -d -m 700 -o trindle -g trindle /home/trindle/.ssh
install -m 600 -o trindle -g trindle /opt/trindle/test-key /home/trindle/.ssh/authorized_keys
rm -f /opt/trindle/test-key
systemctl enable ssh
HOOK
chmod +x "$config/hooks/normal/0400-test-ssh.hook.chroot"
sed -i 's/^remove=/remove=openssh-server /' "$config/includes.chroot/etc/trindle-installer.conf"
grep -q '^remove=openssh-server ' "$config/includes.chroot/etc/trindle-installer.conf"
