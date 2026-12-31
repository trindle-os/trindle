
# machine translated (Turkish), not yet reviewed by a person.

# Said beside a line once its change is saved.
settings-common-saved = Kaydedildi

# Said beside a button that worked, when nothing more is known.
settings-common-done = Tamam

# Words that only say "that worked", in lower case and separated by bars. A line saying one of them under a control that has already moved is left out, as the glow says it. Translate each word, and keep the bars.
settings-common-quiet-words = kaydedildi|bitti|şimdi kullanımda|değiştirildi|ayarlandı|alındı|eklendi|boşaltıldı|kaldırıldı|saklandı|kuruldu|güncellendi|katıldı|kopyalandı|şimdi varsayılan|çalındı|gönderildi|bağlandı|bağlanıyor|açık|kapalı|%80'de durur|tam doluluğa kadar şarj olur|oturum açılınca başlar|saklanıyor ama başlamıyor|güncel

# Said beside a button that failed, when nothing more is known.
settings-common-not-done = Yapılamadı

# Tip of the information button at the top of every Settings page.
settings-common-about-page = Sayfa hakkında

# Tip of the information button on a card: { $name } is the card's heading as it is written.
settings-common-about-card = { $name } hakkında

# Heading of the question when a name is already taken: { $name } is the name.
settings-common-already-there = { $name } zaten var

# Under the question when more of the same kind wait: how many more.
settings-common-same-for-rest-more =
    { $n ->
        [one] Kalanlara uygula ({ $n } tane daha)
       *[other] Kalanlara uygula ({ $n } tane daha)
    }

# Label of the switch that answers the same way for all that wait.
settings-common-same-for-rest = Kalanlara uygula

# Tip of the button that keeps the one already there.
settings-common-skip = Var olanı tut

# Button that replaces the one already there.
# SAFETY: needs a human review before it ships
settings-common-replace = Değiştir

# Spoken name of the Replace button.
# SAFETY: needs a human review before it ships
settings-common-replace-spoken = Var olanı yenisiyle değiştir

# Heading of the line that shows the new one, in the question about a name already taken.
settings-common-being-brought = Yenisi

# Heading of the line that shows the one already there.
settings-common-already-line = Zaten orada olan

# Heading of the line with the Skip and Replace buttons.
# SAFETY: needs a human review before it ships
settings-common-replace-question = Zaten orada olan değiştirilsin mi?

# At the foot of the window while a change is on trial: how many seconds are left.
settings-common-goes-back =
    { $left ->
        [one] { $left } saniye içinde geri alınacak.
       *[other] { $left } saniye içinde geri alınacak.
    }

# At the foot of the window while a change is on trial: the seconds left, then { $more } such as what Escape does.
settings-common-goes-back-more =
    { $left ->
        [one] { $left } saniye içinde geri alınacak. { $more }
       *[other] { $left } saniye içinde geri alınacak. { $more }
    }

# Button at the foot of the window that undoes the change on trial.
settings-common-go-back-now = Şimdi geri al

# Button at the foot of the window that keeps the change on trial.
# SAFETY: needs a human review before it ships
settings-common-keep = Tut

# Heading of the line shown when a page needs a program that is not installed: { $what } is its name.
settings-common-not-available = { $what } kullanılamıyor

# Under that heading: { $package } is the name of the package to install.
settings-common-install-with = Kurmak için şunu çalıştırın: sudo apt install { $package }

# Red words when a web page could not be opened.
settings-common-no-browser = Trindle web sayfasını açamadı, çünkü bir web tarayıcısı başlatamadı.

# Red words when one of Trindle's programs could not be opened: { $name } is its name.
settings-common-could-not-open = { $name } açılamadı.

# Red words when a change could not be kept and nothing more is known.
settings-common-not-saved = Kaydedilemedi.

# Red words when an action needs the system's message bus and there is none.
settings-common-no-system-bus = Trindle bunu yapamadı, çünkü sistemin bir parçası yanıt vermiyor. Bilgisayarı yeniden başlatıp yeniden deneyin.

# Red words when an action needs this login's message bus and there is none.
settings-common-no-session-bus = Oturumun bir parçası yanıt vermediği için işlem yapılamadı. Oturumu kapatıp yeniden açın, sonra yeniden deneyin.

# Red words when the window for choosing a file or folder could not be opened.
settings-common-no-chooser = Trindle dosya ya da klasör seçme penceresini açamadı. Oturumu kapatıp yeniden açın, sonra yeniden deneyin.

# Cause given in red words after an action failed: the disk is full.
settings-common-why-full = Disk dolu.

# Cause given in red words after an action failed: the disk is read only.
settings-common-why-read-only = Trindle şu anda diske yazamıyor.

# Cause given in red words after an action failed: the part of the system that does it is not running.
settings-common-why-not-running = İşi yapan hizmet çalışmıyor.

# Cause given in red words after an action failed: no answer in time.
settings-common-why-slow = Yanıt vermesi çok uzun sürdü. Yeniden deneyin.

# Cause given in red words after an action failed: the password was not given.
# SAFETY: needs a human review before it ships
settings-common-why-password = Parola verilmedi.

# Cause given in red words after an action failed: the account is not allowed.
settings-common-why-not-allowed = Hesabın yetkisi yetmiyor.

# Cause given in red words after an action failed: something needed is missing.
settings-common-why-missing = Bilgisayarda gereken bir şey eksik.

# Red words after an action failed: { $could_not } is what could not be done and { $cause } why.
settings-common-why-then = { $could_not } { $cause }

# A list of names ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-and = { $rest } ve { $last }

# Word drawn in the middle of that picture.
settings-common-ring-name = Halka
# Word drawn in the middle of that picture.
# Shown instead of settings-common-ring-name when the desktop has the bar.
settings-common-ring-name-bar = Çubuk

# Red words under the charge limit switch when the laptop's firmware door could not be opened; { $error } is the system's reason.
charge-no-firmware-door = Trindle dizüstü bilgisayarın şarj denetimlerine ulaşamadı: { $error }

# Red words under the charge limit switch when the laptop's firmware refused the limit.
charge-firmware-refused = Dizüstü bilgisayar şarj sınırını kabul etmedi.

# Red words under the charge limit switch on a computer that cannot stop charging early.
charge-not-allowed = Bilgisayar şarjın erken durdurulmasına izin vermiyor.

# Red words under the charge limit switch when a battery setting file could not be written; { $path } is the file and { $error } the system's reason.
charge-could-not-set = { $path } ayarlanamadı: { $error }

# Heading of the note, shown by the welcome window and the ring, to someone trying Trindle in a virtual machine.
graphics-vm-title = Sanal makine

# Note to someone in a virtual machine that has 3D graphics; { $machine } is the machine's name.
graphics-vm-body-fast = Trindle, { $machine } içinde çalışıyor. Orada iyi çalışır, ancak sanal makine gerçek bir bilgisayar kadar hızlı veya akıcı olmaz; bu yüzden hızını gerçek donanımda değerlendirin.

# Note to someone in a virtual machine without 3D graphics; { $machine } is the machine's name.
graphics-vm-body-slow = Trindle, { $machine } içinde 3B grafik olmadan çalışıyor. Normalde grafik yongasının çizeceği her şeyi işlemci çiziyor, bu yüzden pencereler, videolar ve web sayfaları gerçek bir bilgisayardakinden yavaş hissettirir ve Trindle animasyonlarını kapatır. Ana bilgisayar destekliyorsa sanal makinenin ekran ayarlarında 3B hızlandırmayı açın. Büyük fark yaratır. Gerçek bilgisayarlar etkilenmez.
# Short note for the notification card, which cuts long words; { $machine } is the machine's name.
graphics-vm-notice-fast = { $machine } içinde çalışıyor. Sanal makine gerçek bilgisayardan yavaştır; hızı gerçek donanımda değerlendirin.
graphics-vm-notice-slow = { $machine } içinde 3B grafik olmadan çalışıyor, bu yüzden daha yavaş. Sanal makinenin ekran ayarlarında 3B hızlandırmayı açın.
# A list of choices ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-or = { $rest } veya { $last }
settings-common-desktop-only = Değiştirmek için masaüstünden açın
