
# machine translated (Indonesian), not yet reviewed by a person.

# Heading of the box when the question that came with it was empty.
# SAFETY: needs a human review before it ships
unlock-title-default = Kata sandi disk

# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
# SAFETY: needs a human review before it ships
unlock-title-encryption = Masukkan kata sandi disk

# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = Tampilkan

# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = Sembunyikan

# Key hint under the box: F1 restarts the computer.
unlock-restart = Mulai ulang

# Key hint under the box: F2 turns the computer off.
unlock-turn-off = Matikan

# Red line inside the card when Enter is pressed with nothing typed.
# SAFETY: needs a human review before it ships
unlock-type-first = Ketik kata sandi, lalu tekan Enter

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = Chip keamanan tidak membuka kunci disk. Pembaruan BIOS dapat menyebabkannya.

# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = Nyalakan lagi di Pengaturan, Perangkat keras, Gunakan chip lagi.

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = Chip keamanan tidak ditemukan. Mungkin dimatikan di BIOS.

# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = Nyalakan lagi di BIOS agar mulai tanpa kata sandi.

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = Masukkan PIN atau kata sandi disk

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PIN salah

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = Terlalu banyak PIN salah.

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = Chip keamanan terkunci setelah terlalu banyak PIN salah.

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = Berkas mulai berubah, jadi chip tidak membuka kunci disk.

# Second line under unlock-start-changed.
unlock-start-changed-fix = Wajar setelah pembaruan.

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = Periksa kode di ponsel terlebih dahulu.

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = Tidak ada kode: berkas mulai berubah.

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = Ketik kata sandi hanya jika Trindle sudah memberi tahu.

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = PIN baru, 6 sampai 12 digit

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = Ulangi PIN baru

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = Perlu PIN lebih panjang. Esc untuk lewati.
