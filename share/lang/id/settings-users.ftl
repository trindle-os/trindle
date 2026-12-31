# machine translated (Indonesian), not yet reviewed by a person.

# Name of the Users page, in the page list and as its heading.
settings-users-title = Pengguna

# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = akun orang kata sandi password gambar foto administrator pengguna sidik jari pembaca fingerprint finger reader

# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = Menunggu kata sandi…

# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = Tidak ada administrator, jadi tidak ada yang dapat memasang atau mengubah hal untuk semua orang.

# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = Satu orang memakai komputer, seorang administrator.

# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = Satu orang memakai komputer.

# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
       *[other] { $n } orang memakai komputer. Yang sedang masuk adalah administrator.
    }

# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
       *[other] { $n } orang memakai komputer. Satu di antaranya administrator.
    }

# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
       *[other] { $n } orang memakai komputer. { $a } di antaranya administrator.
    }

# Under a person's name on their card when the card is yours.
settings-users-this-is-you = Sedang masuk

# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = Nama login

# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = Pilih gambar

# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = Gambar

# Tip of the round button on a person's card that changes their password.
settings-users-change-password = Ganti kata sandi

# Tip of the round button on a person's card that deletes them and their files.
# SAFETY: needs a human review before it ships
settings-users-delete = Hapus akun dan file

# Said beside a person once they are deleted.
# SAFETY: needs a human review before it ships
settings-users-deleted = Dihapus

# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
# SAFETY: needs a human review before it ships
settings-users-administrator = Administrator

# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = Hak administrator tidak dapat dicabut dari akun yang sedang dipakai.

# Said beside a person after they are made an administrator.
settings-users-admin-now = Sekarang administrator

# Said beside a person after they stop being an administrator.
# SAFETY: needs a human review before it ships
settings-users-admin-no-longer = Bukan administrator lagi

# Typing box in the change password form, for your own current password.
# SAFETY: needs a human review before it ships
settings-users-current-password = Kata sandi saat ini

# Typing box in the change password form for the new password.
# SAFETY: needs a human review before it ships
settings-users-new-password = Kata sandi baru

# Typing box in the change password form where the new password is typed again.
settings-users-again = Ulangi kata sandi

# Button in the change password form that saves the new password.
settings-users-save = Simpan

# Spoken name of the Save button in the change password form.
settings-users-save-new = Simpan kata sandi

# Tip of the button that closes a form on the Users page without saving.
# SAFETY: needs a human review before it ships
settings-users-cancel = Batal

# Red words in the change password form when your current password was left empty.
settings-users-need-current = Masukkan juga kata sandi saat ini, agar login tersimpan tetap berfungsi.

# Red words in the change password form when the new password is too short.
# SAFETY: needs a human review before it ships
settings-users-at-least-8 = Minimal 8 karakter.

# Red words in the change password form when the two new passwords differ.
settings-users-no-match = Kata sandi tidak sama.

# Said beside a person once their password is changed.
# SAFETY: needs a human review before it ships
settings-users-password-changed = Kata sandi diganti

# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = Kata sandi diganti, tetapi login tersimpan masih memakai kata sandi lama.

# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = Pilih gambar PNG, JPG, atau WebP.

# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = Gambar tidak dapat diganti. Coba lagi.

# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = Gambar tampil di layar login, tetapi Trindle tidak dapat membagikannya ke program lain.

# Heading of the form for adding a person.
settings-users-add-someone = Tambah orang

# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = Akun baru

# Typing box in the Add someone form for the person's full name.
settings-users-full-name = Nama lengkap

# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = Nama login, huruf kecil

# Typing box in the Add someone form for the first password.
# SAFETY: needs a human review before it ships
settings-users-password = Kata sandi

# Tip of the button that adds the new person.
settings-users-add-this = Tambah orang

# Red words when the login name typed is not allowed.
settings-users-login-rules = Nama login berupa huruf kecil dan angka, diawali huruf.

# Red words when the new person's password is too short.
# SAFETY: needs a human review before it ships
settings-users-password-8 = Kata sandi minimal 8 karakter.

# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name } sudah ada.

# Heading of the Saved logins card.
settings-users-saved-logins = Login tersimpan

# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
settings-users-kept-trindle = Ada di gantungan kunci Trindle

# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
settings-users-kept-gnome = Ada di gantungan kunci GNOME

# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = Trindle tidak dapat memindahkannya saat login.

# Tip of the button that moves saved logins to Trindle's keyring.
settings-users-move-keyring = Pindahkan ke gantungan kunci Trindle

# Typing box for your password in the form for moving saved logins.
settings-users-your-password = Kata sandi login

# Tip of the button that starts moving the saved logins.
settings-users-go-ahead = Pindahkan sekarang

# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
# SAFETY: needs a human review before it ships
settings-users-password-for = Kata sandi untuk { $name }

# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = Ketik kata sandi login.

# Said beside the Saved logins line while they are copied.
settings-users-copying = Menyalin login tersimpan…

# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = { $n } disalin

# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
# SAFETY: needs a human review before it ships
settings-users-nothing-moved =
    { $n ->
       *[other] Belum ada yang dipindahkan. Ketik kata sandi untuk { $names }.
    }

# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = Tidak dapat diselesaikan. Coba lagi.

# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = Memeriksa akun…

# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = Orang

# Under the Administrator line of the placeholder card.
settings-users-looking = Memuat…

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = Sidik jari

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = Tambahkan sidik jari

# Name of the list for choosing which finger to add.
settings-users-fingers-which = Jari

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = Tambahkan jari

# Name of the button that stops adding a finger.
settings-users-fingers-stop = Berhenti

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = Lepas sidik jari

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = { $done } dari { $all } sentuhan

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = { $done } dari { $all } gesekan

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = Sentuh, angkat, ulangi

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = Gesekkan jari melintasi pembaca

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = Pembaca tidak dapat membacanya. Sentuh lagi.

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = Pembaca tidak dapat membacanya. Gesek lagi.

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = Menunggu kata sandi. Jangan sentuh pembaca dulu.

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = Menunggu ponsel, lalu kata sandi. Jangan sentuh pembaca dulu.

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = Tidak terbaca. Sentuh lagi, tekan sedikit lebih kuat dan jangan bergerak.

# While adding: a swipe was too short.
settings-users-fingers-retry-short = Gesekan terlalu pendek. Gesek lagi, sampai ke ujung.

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = Jari tidak di tengah. Sentuh lagi dengan jari di tengah.

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = Angkat jari, lalu sentuh lagi.

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = Jari itu sudah tersimpan di pembaca, mungkin oleh sistem lain, dan tidak dapat ditampilkan di sini. Coba jari lain.

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = Jumlah maksimum sidik jari tercapai.

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = Pembaca dicabut.

# Red words when another program is using the reader.
settings-users-fingers-busy = Program lain sedang memakai pembaca. Coba lagi sebentar lagi.

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = Tidak ada yang ditambahkan. Kata sandi tidak diberikan.

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = Tidak ada sentuhan yang terdeteksi cukup lama, jadi penambahan berhenti. Coba lagi.

# Red words when adding failed for any other reason.
settings-users-fingers-failed = Tidak dapat menambahkan sidik jari. Coba lagi.

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = Tidak dapat membaca sidik jari yang tersimpan. Coba lagi.

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = Tidak dapat menghapus sidik jari, jadi sidik jari masih membuka kunci layar. Coba lagi.

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = Sidik jari masih tersimpan. Kata sandi tidak diberikan.

# The names of the fingers.
settings-users-finger-right-index = Jari telunjuk kanan

settings-users-finger-left-index = Jari telunjuk kiri

settings-users-finger-right-thumb = Jempol kanan

settings-users-finger-left-thumb = Jempol kiri

settings-users-finger-right-middle = Jari tengah kanan

settings-users-finger-left-middle = Jari tengah kiri

settings-users-finger-right-ring = Jari manis kanan

settings-users-finger-left-ring = Jari manis kiri

settings-users-finger-right-little = Jari kelingking kanan

settings-users-finger-left-little = Jari kelingking kiri

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = Masuk otomatis

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = Gantungan kunci tetap terkunci

# Said beside a person after automatic login is turned on.
settings-users-auto-now = Masuk secara otomatis

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = Menanyakan kata sandi
