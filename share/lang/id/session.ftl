
# machine translated (Indonesian), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = Masukkan PIN

# Heading of the card when the password is the way in.
# SAFETY: needs a human review before it ships
session-lock-locked = Terkunci

# Button under the PIN card that changes to typing the password.
# SAFETY: needs a human review before it ships
session-lock-use-password = Gunakan kata sandi

# Button under the password card that changes to typing a PIN.
# SAFETY: needs a human review before it ships
session-lock-use-pin = Gunakan PIN

# Name shown beside the phone button, to unlock with the person's phone.
# SAFETY: needs a human review before it ships
session-lock-use-phone = Gunakan ponsel

# Shown while the typed password or PIN is being checked.
session-lock-checking = Memeriksa…

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = Waktu PIN habis. Ketik kata sandi.

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = Terlalu banyak PIN salah. Gunakan kata sandi.

# Shown after a wrong PIN, with how many tries are left (1 is one try left).
# SAFETY: needs a human review before it ships
session-lock-wrong-pin =
    { $n ->
       *[other] PIN salah. Sisa { $n } percobaan.
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = Menghubungi ponsel…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = Tidak dapat membuka kunci dengan ponsel. Gunakan PIN.

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = Tidak dapat membuka kunci dengan ponsel. Ketik kata sandi.

# Shown when the password typed is not the person's password.
session-lock-wrong-password = Kata sandi salah.

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = Memulai desktop

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = Gambar lebih besar dari layar dan memakai memori tambahan.

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = Wallpaper bergerak memakai lebih banyak memori dan baterai.
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = Tanpa grafis 3D, jadi diam.

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = lebih besar dari 4K

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = lebih besar dari layar

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = lebih dari 20 MB (200 MB animasi)

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = lebih dari 20 MB

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = lebih dari 200 MB

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } atau { $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
       *[other] Trindle melewati { $count } gambar karena { $why }.
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = Pemeriksaan terlalu lama. Coba lagi.

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = Mulai ulang seluruh desktop?

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = Setiap jendela yang terbuka akan ditutup. Apa pun yang belum disimpan akan hilang.

# Tip of the round button that leaves everything as it is.
session-restart-cancel = Batal

# Main button that restarts the whole desktop.
session-restart-go = Mulai ulang
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = Mengunci layar sebelum tidur

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = Masih memeriksa. Coba lagi sebentar lagi.

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
       *[other] Terlalu banyak percobaan salah. Coba lagi dalam { $n } detik.
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = Atau pakai sidik jari

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = Sidik jari tidak dikenali.

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = Tidak dapat membaca sidik jari. Coba lagi.

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = Terlalu banyak percobaan sidik jari. Gunakan kata sandi.
