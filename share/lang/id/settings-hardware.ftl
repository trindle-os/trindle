# machine translated (Indonesian), not yet reviewed by a person.

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = Perangkat keras

# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = perangkat keras perangkat driver firmware pci usb grafis suara jaringan bluetooth penyimpanan kamera papan ketik mouse hilang masalah chip

# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
       *[other] { $n } perangkat memiliki driver yang berfungsi.
    }

# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
       *[other] { $n } perangkat perlu diperhatikan.
    }

# Card names, one for each kind of device.
settings-hardware-kind-graphics = Grafis

settings-hardware-kind-sound = Suara

settings-hardware-kind-network = Jaringan

settings-hardware-kind-bluetooth = Bluetooth

settings-hardware-kind-storage = Penyimpanan

settings-hardware-kind-input = Papan ketik dan mouse

settings-hardware-kind-camera = Kamera

settings-hardware-kind-other = Lainnya

# Under a device that works; name is the driver's name.
settings-hardware-driver = Berfungsi. Driver: { $name }

# Under a device that works when the driver's name is not known.
settings-hardware-working = Berfungsi

# Under a device that has no driver.
settings-hardware-no-driver = Tidak ada driver

# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = Firmware hilang

# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = Tidak ada driver yang digunakan

# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = Perangkat tidak dikenal { $id }

# Card name.
settings-hardware-chip = Chip keamanan

# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = Chip tidak membuka kunci disk saat mulai, jadi kata sandi diminta. Penyebab umumnya pembaruan BIOS.
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = Disk tidak memiliki kunci chip, jadi kata sandi diminta.

# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = Gunakan chip lagi

# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = Kata sandi disk

# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = Batal

# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = Ketik kata sandi disk dulu.

# Beside the line while it works.
settings-hardware-chip-waiting = Menyiapkan chip

# Once it worked.
settings-hardware-chip-done = Chip akan membuka disk mulai dari awal berikutnya.

# Card name.
settings-hardware-wl = Driver Wi-Fi

# The card's line.
settings-hardware-wl-line = Driver Wi-Fi Broadcom

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = Pasang driver Wi-Fi

# Beside the line while it installs.
settings-hardware-wl-working = Memasang driver Wi-Fi

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = Terpasang. Jika Wi-Fi tidak muncul di Jaringan, mulai ulang.

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = Driver Wi-Fi tidak terpasang.

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = Kata sandi untuk layar biru

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = Mulai ulang untuk menyelesaikan, ikuti langkah di bawah.

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = PIN baru
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = Ulangi PIN
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = Kedua PIN tidak sama.

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = Menunggu kata sandi disk. Sampai saat itu, chip membuka seperti sebelumnya.
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = Setelah dipindahkan, setiap kernel atau boot loader baru meminta kata sandi disk sekali.
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = Mulai berikutnya akan meminta kata sandi disk sekali.

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = Pindahkan

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = Kata sandi terlupa

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = Kata sandi disk baru

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = Ulangi

# Button that sets the new disk password.
settings-hardware-chip-set-password = Atur kata sandi

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = Kata sandi tidak cocok.

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = Ketik kata sandi disk baru.

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = Selesai dipindahkan. Chip membuka disk mulai dari awal berikutnya.

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = Kata sandi diatur.

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = PIN

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = Berkas mulai berubah di luar pembaruan.
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = Ini bukan mulai Trindle yang biasa.
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = Kunci Secure Boot berubah. Tanpa pembaruan firmware, mungkin ada yang mengutak-atik komputer.
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot mati. Nyalakan di BIOS untuk memakai chip.
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = Firmware dan kunci Secure Boot berubah. Tanpa pembaruan firmware, mungkin ada yang mengutak-atik komputer.
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = Setujui perubahan kunci
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = Setujui perubahan
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = Chip tidak lagi membuka disk.
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = Header disk diubah di luar Trindle.
settings-hardware-chip-older-left = Kunci lama tidak dihapus

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = Kode ponsel

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = Tampilkan kode
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = Perbaiki berkas mulai
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = Sudah diperbaiki. Mulai ulang komputer.
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = Perlu mulai UEFI.
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = Perlu mulai UEFI 64-bit.
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = Firmware atau driver sebuah kartu berubah. Tanpa pembaruan firmware atau kartu baru, mungkin ada yang mengutak-atik komputer ini.
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = Setujui perubahan firmware
