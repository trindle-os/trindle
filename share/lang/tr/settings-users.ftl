
# machine translated (Turkish), not yet reviewed by a person.

# Name of the Users page, in the page list and as its heading.
settings-users-title = Kullanıcılar

# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = hesaplar kişiler parola resim fotoğraf yönetici parmak izi parmak okuyucu fingerprint finger reader

# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = Parola bekleniyor…

# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = Kimse yönetici değil, bu yüzden kimse herkes için bir şey kuramaz veya değiştiremez.

# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = Bilgisayarı yönetici olan tek kişi kullanıyor.

# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = Bilgisayarı tek kişi kullanıyor.

# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
        [one] Bilgisayarı yönetici olan { $n } kişi kullanıyor.
       *[other] Bilgisayarı { $n } kişi kullanıyor. Oturum açmış olan kişi yönetici.
    }

# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
        [one] Bilgisayarı yönetici olan { $n } kişi kullanıyor.
       *[other] Bilgisayarı { $n } kişi kullanıyor. Biri yönetici.
    }

# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
        [one] Bilgisayarı { $n } kişi kullanıyor. { $a } kişi yönetici.
       *[other] Bilgisayarı { $n } kişi kullanıyor. { $a } kişi yönetici.
    }

# Under a person's name on their card when the card is yours.
settings-users-this-is-you = Şu an oturum açık

# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = Oturum açma adı

# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = Bir resim seçin

# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = Resimler

# Tip of the round button on a person's card that changes their password.
settings-users-change-password = Parolayı değiştir

# Tip of the round button on a person's card that deletes them and their files.
# SAFETY: needs a human review before it ships
settings-users-delete = Hesabı ve dosyaları sil

# Said beside a person once they are deleted.
# SAFETY: needs a human review before it ships
settings-users-deleted = Silindi

# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
# SAFETY: needs a human review before it ships
settings-users-administrator = Yönetici

# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = Kullanımdaki hesaptan yönetici yetkisi kaldırılamaz.

# Said beside a person after they are made an administrator.
settings-users-admin-now = Artık yönetici

# Said beside a person after they stop being an administrator.
# SAFETY: needs a human review before it ships
settings-users-admin-no-longer = Artık yönetici değil

# Typing box in the change password form, for your own current password.
# SAFETY: needs a human review before it ships
settings-users-current-password = Şimdiki parola

# Typing box in the change password form for the new password.
# SAFETY: needs a human review before it ships
settings-users-new-password = Yeni parola

# Typing box in the change password form where the new password is typed again.
settings-users-again = Parola tekrarı

# Button in the change password form that saves the new password.
settings-users-save = Kaydet

# Spoken name of the Save button in the change password form.
settings-users-save-new = Parolayı kaydet

# Tip of the button that closes a form on the Users page without saving.
# SAFETY: needs a human review before it ships
settings-users-cancel = İptal

# Red words in the change password form when your current password was left empty.
settings-users-need-current = Kayıtlı oturum açma bilgilerinin çalışmaya devam etmesi için şimdiki parolayı da girin.

# Red words in the change password form when the new password is too short.
# SAFETY: needs a human review before it ships
settings-users-at-least-8 = En az 8 karakter kullanın.

# Red words in the change password form when the two new passwords differ.
settings-users-no-match = Parolalar eşleşmiyor.

# Said beside a person once their password is changed.
# SAFETY: needs a human review before it ships
settings-users-password-changed = Parola değiştirildi

# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = Parola değiştirildi, ancak kayıtlı oturum açma bilgileri hâlâ eski parolayı kullanıyor.

# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = PNG, JPG veya WebP resmi seçin.

# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = Resim değiştirilemedi. Yeniden deneyin.

# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = Resim oturum açma ekranında görünür, ancak Trindle onu diğer programlarla paylaşamadı.

# Heading of the form for adding a person.
settings-users-add-someone = Biri ekle

# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = Yeni hesap

# Typing box in the Add someone form for the person's full name.
settings-users-full-name = Tam ad

# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = Oturum açma adı, küçük harf

# Typing box in the Add someone form for the first password.
# SAFETY: needs a human review before it ships
settings-users-password = Parola

# Tip of the button that adds the new person.
settings-users-add-this = Kişi ekle

# Red words when the login name typed is not allowed.
settings-users-login-rules = Oturum açma adları küçük harf ve rakamlardan oluşur, harfle başlar.

# Red words when the new person's password is too short.
# SAFETY: needs a human review before it ships
settings-users-password-8 = Parola en az 8 karakter olmalı.

# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name } zaten var.

# Heading of the Saved logins card.
settings-users-saved-logins = Kayıtlı oturum açma bilgileri

# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
settings-users-kept-trindle = Trindle'ın anahtarlığında

# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
settings-users-kept-gnome = GNOME'un anahtarlığında

# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = Trindle bunları oturum açılırken taşıyamadı.

# Tip of the button that moves saved logins to Trindle's keyring.
# SAFETY: needs a human review before it ships
settings-users-move-keyring = Trindle'ın anahtarlığına taşı

# Typing box for your password in the form for moving saved logins.
settings-users-your-password = Oturum açma parolası

# Tip of the button that starts moving the saved logins.
# SAFETY: needs a human review before it ships
settings-users-go-ahead = Şimdi taşı

# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
# SAFETY: needs a human review before it ships
settings-users-password-for = { $name } için parola

# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = Oturum açma parolasını yazın.

# Said beside the Saved logins line while they are copied.
settings-users-copying = Kayıtlı oturum açma bilgileri kopyalanıyor…

# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = { $n } kopyalandı

# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
# SAFETY: needs a human review before it ships
settings-users-nothing-moved =
    { $n ->
        [one] Henüz hiçbir şey taşınmadı. { $names } için parolayı yazın.
       *[other] Henüz hiçbir şey taşınmadı. { $names } için parolaları yazın.
    }

# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = Tamamlanamadı. Yeniden deneyin.

# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = Hesaplar denetleniyor…

# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = Kişiler

# Under the Administrator line of the placeholder card.
settings-users-looking = Yükleniyor…

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = Parmak izleri

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = Parmak izi ekle

# Name of the list for choosing which finger to add.
settings-users-fingers-which = Parmak

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = Parmak ekle

# Name of the button that stops adding a finger.
settings-users-fingers-stop = Eklemeyi durdur

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = Parmak izini kaldır

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = { $all } dokunuştan { $done }

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = { $all } kaydırmadan { $done }

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = Dokunun, kaldırın, tekrarlayın

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = Bir parmağı okuyucunun üzerinden kaydırın

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = Okuyucu bunu okuyamadı. Yeniden dokunun.

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = Okuyucu bunu okuyamadı. Yeniden kaydırın.

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = Parola bekleniyor. Okuyucuya henüz dokunmayın.

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = Önce telefon, sonra parola bekleniyor. Okuyucuya henüz dokunmayın.

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = Okunamadı. Biraz daha sıkı bastırıp kıpırdatmadan yeniden dokunun.

# While adding: a swipe was too short.
settings-users-fingers-retry-short = Kaydırma çok kısa. Bir uçtan diğerine yeniden kaydırın.

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = Parmak ortalanmadı. Parmağınızı ortaya koyup yeniden dokunun.

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = Parmağınızı kaldırın, sonra yeniden dokunun.

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = Bu parmak, belki başka bir sistem tarafından, okuyucuda zaten kayıtlı ve burada gösterilemiyor. Başka bir parmak deneyin.

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = En fazla parmak izi sayısına ulaşıldı.

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = Okuyucu çıkarıldı.

# Red words when another program is using the reader.
settings-users-fingers-busy = Başka bir program okuyucuyu kullanıyor. Birazdan yeniden deneyin.

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = Hiçbir şey eklenmedi. Parola verilmedi.

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = Bir süre dokunma algılanmadı, bu yüzden ekleme durdu. Yeniden deneyin.

# Red words when adding failed for any other reason.
settings-users-fingers-failed = Parmak izi eklenemedi. Yeniden deneyin.

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = Kayıtlı parmak izleri okunamadı. Yeniden deneyin.

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = Parmak izi kaldırılamadı, bu yüzden ekranın kilidini hâlâ açıyor. Yeniden deneyin.

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = Parmak izi hâlâ kayıtlı. Parola verilmedi.

# The names of the fingers.
settings-users-finger-right-index = Sağ işaret parmağı

settings-users-finger-left-index = Sol işaret parmağı

settings-users-finger-right-thumb = Sağ başparmak

settings-users-finger-left-thumb = Sol başparmak

settings-users-finger-right-middle = Sağ orta parmak

settings-users-finger-left-middle = Sol orta parmak

settings-users-finger-right-ring = Sağ yüzük parmağı

settings-users-finger-left-ring = Sol yüzük parmağı

settings-users-finger-right-little = Sağ serçe parmak

settings-users-finger-left-little = Sol serçe parmak

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = Otomatik oturum aç

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = Anahtarlık kilitli kalır

# Said beside a person after automatic login is turned on.
settings-users-auto-now = Otomatik oturum açar

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = Parola sorar
