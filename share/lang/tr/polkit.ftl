
# machine translated (Turkish), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = Yönetici parolası

# Under the heading: whose password the box is for; the person's name comes in.
# SAFETY: needs a human review before it ships
polkit-password-for = { $user } için parola

# Button that lets the step go ahead once the password is typed.
# SAFETY: needs a human review before it ships
polkit-allow = İzin ver

# Button that stops the step and closes the question.
# SAFETY: needs a human review before it ships
polkit-cancel = İptal

# Said when the password typed is not accepted, and the question is asked again.
# SAFETY: needs a human review before it ships
polkit-not-accepted = Parola yanlış. Yeniden deneyin.

# Name a screen reader speaks for the password question window.
polkit-spoken = Parola

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] Başka bir istek bekliyor.
       *[other] { $n } istek daha bekliyor.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Sürücüler, yer açmadan önce anlık görüntü almak için bir yöneticinin parolasına ihtiyaç duyar.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Sürücüler, yer açarken takas dosyasını kapatmak için bir yöneticinin parolasına ihtiyaç duyar.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Sürücüler, takas dosyasını yeniden açmak için bir yöneticinin parolasına ihtiyaç duyar.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = Otomatik güncellemeyi aç

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = Otomatik güncellemeyi kapat

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = { $name } kişisini ekle
polkit-step-password = { $name } parolasını değiştir
polkit-step-admin-on = { $name } kişisini yönetici yap
polkit-step-admin-off = { $name } kişisinin yöneticiliğini kaldır
polkit-step-delete = { $name } kişisini ve dosyalarını sil
polkit-step-face = { $name } resmini değiştir
polkit-step-face-remove = { $name } resmini kaldır
polkit-step-hands-clicker = Oturum açılışında tıklama yardımcısını açık tut
polkit-step-hands-plugin = { $name } için fare ve klavye seçimini sakla
polkit-step-chip-reseal = Çiple disk kilidi açmayı yenile
polkit-step-locale = { $name } dilini ekle
polkit-step-locale-remove = { $name } dilini kaldır
polkit-step-hostname = Bilgisayarı { $name } olarak yeniden adlandır
polkit-step-apt-refresh = Debian güncellemelerini denetle
polkit-step-apt-upgrade = Debian paketlerini ve Trindle'ı güncelle
polkit-step-apt-upgrade-named =
    { $count ->
        [one] { $names } Debian paketini ve Trindle'ı güncelle
       *[other] { $count } Debian paketini ve Trindle'ı güncelle: { $names }
    }
polkit-step-apt-upgrade-debian = Debian paketlerini güncelle
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] { $names } Debian paketini güncelle
       *[other] { $count } Debian paketini güncelle: { $names }
    }
polkit-step-apt-upgrade-trindle = Trindle'ı güncelle
polkit-step-source-add = { $name } yükle
polkit-step-source-custom = { $name } yazılım kaynağını ekle
polkit-step-source-remove = { $name } kaldır
polkit-step-charge-limit-on = Şarjı %80 ile sınırla
polkit-step-charge-limit-off = Şarjın %100'e çıkmasına izin ver
polkit-step-boot-menu-shown = Açılış menüsünü göster
polkit-step-boot-menu-hidden = Açılış menüsünü gizle
polkit-step-update-checks-on = Güncelleme denetimlerini aç
polkit-step-update-checks-off = Güncelleme denetimlerini kapat
polkit-step-security-updates-on = Otomatik güvenlik güncellemelerini aç
polkit-step-security-updates-off = Otomatik güvenlik güncellemelerini kapat
polkit-step-radio-wifi = Wi-Fi'ı aç
polkit-step-radio-bluetooth = Bluetooth'u aç
polkit-step-bluetooth-off = Bluetooth'u kapat
polkit-step-bluetooth-hide = Bilgisayarı diğer aygıtlardan gizle
polkit-step-firewall-sharing-on = Diğer bilgisayarların paylaşılan klasörlere erişmesine izin ver
polkit-step-firewall-sharing-off = Diğer bilgisayarların paylaşılan klasörlere erişmesini durdur
polkit-step-firewall-on = Güvenlik duvarını aç
polkit-step-firewall-off = Güvenlik duvarını kapat
polkit-step-firewall-plugin = { $name } eklentisi için güvenlik duvarı bağlantı noktalarını aç
polkit-step-firewall-plugin-close = { $name } eklentisinin güvenlik duvarı bağlantı noktalarını kapat
polkit-step-firewall-port-open = { $name } güvenlik duvarı bağlantı noktasını aç
polkit-step-firewall-port-close = { $name } güvenlik duvarı bağlantı noktasını kapat
polkit-step-firmware-update = Üretici yazılımını güncelle
polkit-step-firmware-update-named = { $names } üretici yazılımını güncelle
polkit-step-tailscale-on = Tailscale'i aç
polkit-step-tailscale-off = Tailscale'i kapat
polkit-step-remove = { $name } kaldır
polkit-step-install = { $name } yükle
polkit-step-flatpak-on = Flatpak yükle
polkit-step-flatpak-off = Flatpak'i ve uygulamalarını kaldır
polkit-step-wifi-driver-install = Wi-Fi sürücüsünü yükle
polkit-step-dns-on = Özel DNS'i aç
polkit-step-dns-off = Özel DNS'i kapat
polkit-step-dns-allow = { $name } adresini asla engelleme
polkit-step-dns-block = { $name } adresini yeniden engelle
polkit-step-dns-provider = Özel DNS için { $name } kullan
polkit-step-plugin-catalogue-restart = Eklenti kataloğunu yeniden başlat
polkit-step-snapshot-create = Anlık görüntü al
polkit-step-snapshot-delete = { $name } anlık görüntüsünü sil
polkit-step-snapshot-restore = { $name } anlık görüntüsünü geri yükle
polkit-step-snapshot-forget = Geri yüklemeden sonra saklanan sistemi sil
polkit-step-zram-on = Sıkıştırılmış belleği aç
polkit-step-zram-off = Sıkıştırılmış belleği kapat
polkit-step-home-snapshots-on = Ana klasör anlık görüntülerini aç
polkit-step-home-snapshots-off = Ana klasör anlık görüntülerini kapat
polkit-step-home-snapshots-keep = Ana klasör anlık görüntülerinin saklanma süresini değiştir
polkit-step-home-snapshots-clear = Tüm ana klasör anlık görüntülerini sil
polkit-step-split-lock-on = Bölünmüş kilit yavaşlatmayı aç
polkit-step-split-lock-off = Bölünmüş kilit yavaşlatmayı kapat
polkit-step-games-drive = Sürücüyü oyunlar için kullan
polkit-step-games-drive-forget = Sürücüyü oyunlar için kullanmayı bırak
polkit-step-voice-install = Voice yükle
polkit-step-voice-remove = Voice kaldır
polkit-step-voice-tools-remove = Voice araçlarını kaldır
polkit-step-mount = { $name } paylaşımını bağla
polkit-step-unmount = { $name } paylaşımının bağlantısını kes
polkit-step-unmount-all = Tüm paylaşımların bağlantısını kes
polkit-step-sharing-setup = Klasör paylaşımını kur
polkit-step-sharing-password = Paylaşım parolasını değiştir
polkit-step-read-only-on = Sistem korumasını aç
polkit-step-read-only-off = Sistem korumasını kapat
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Sistem ayarlarını değiştir
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } ve { $n } tane daha

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = { $name } programını yönetici olarak çalıştır
# The live system's installer asking for the password.
polkit-run-installer = Trindle'ı yükle
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = { $name } eklentisini yönetici olarak çalıştır
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } ({ $asker } istedi)
# When only the program that asked is known.
polkit-asked-only-by = { $asker } için yönetici erişimi

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = { $name } için otomatik oturum aç

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = { $name } için otomatik oturum açmayı durdur

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Disk kilidi açmayı çipe taşı

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Disk parolasını ayarla

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Telefon kodunu göster
polkit-step-chip-repair = Başlangıç dosyalarını onar
polkit-step-smb-new = Daha önce kullanılmamış bir bilgisayardaki paylaşılan klasörü aç
polkit-step-smb-outside = Yerel ağ dışındaki bir paylaşılan klasörü aç
polkit-step-hands-clicker-off = Tıklama yardımcısını kapat
polkit-step-hands-plugin-drop = { $name } için fare ve klavye seçimini kaldır

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = Sesli okumayı aç
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = Ekran klavyesini aç
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = { $name } aygıtını gerçek klavye veya fare say
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = { $name } ile eşleştir
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Klavye eşleştir: { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Fare eşleştir: { $name }
polkit-ask-forget = { $name } aygıtını kaldır
polkit-pair-code = Klavyede yaz, sonra Enter'a bas
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = Bilgisayarı diğer aygıtlara görünür yap
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = { $name } eklentisinin klavye, fare ve panoyu denetlemesine izin ver
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = { $name } eklentisinin fare ve klavyeyi başka bir bilgisayarla paylaşmasına izin ver
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = { $name } klasörünü yapay zekâ programlarıyla paylaş
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = Parola
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = Parola girilmedi
