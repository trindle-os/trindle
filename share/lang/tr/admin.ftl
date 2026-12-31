
# machine translated (Turkish), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = Bu oturum açma adı kullanılamaz.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = Bu oturum açma adı çok uzun.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = { $name } adında biri yok.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-system = { $name } bir sistem hesabı olduğu için Trindle onu değiştirmedi.

# Red words in Settings when no password reached the helper that sets it.
# SAFETY: needs a human review before it ships
admin-password-none = Parola verilmedi.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
# SAFETY: needs a human review before it ships
admin-password-short =
    { $n ->
        [one] Parola en az { $n } karakter olmalı.
       *[other] Parola en az { $n } karakter olmalı.
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = Parola satır sonu içeremez.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } zaten var.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-only-admin = { $name } tek yöneticidir, bu yüzden yönetici olarak kalmalıdır.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = Oturumu açık olan hesap silinemez.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-delete-picture-kept = Trindle { $name } hesabını sildi, ancak oturum açma ekranındaki resmini kaldıramadı: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = Bu resim çok büyük.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = Bu, Trindle'ın yaptığı bir resim değil.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle, oturum açma ekranının resim klasörüne erişmesini sağlayamadı: { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = Bu bir dil adı değil.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle, Debian'ın dil listesini okuyamadı: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian { $code } dilini tanımıyor.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = Bilgisayar adında yalnızca harf, rakam ve tire kullanılabilir. En çok 63 karakter olabilir ve tireyle başlayıp bitemez.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = Şarj sınırı şimdilik açık, ancak bilgisayar kapatılınca kaybolur: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = Tam doluluğa şarj şimdilik açık, ancak bilgisayar bir sonraki açıldığında sınır geri gelir: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-sharing-still-on = Trindle paylaşımı kapatamadığı için diğer bilgisayarlar hâlâ bağlanabilir: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = Bu bir eklenti kimliği değil.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = Böyle bir kişi yok.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = Bu kişinin klasörü yok.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Trindle izin verilen eklentilerin listesini kaydedemedi: { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = Böyle bir eklenti yok.

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = Hiçbir şey güncellenmedi. Trindle kendisinin hangi sürümünün kurulu olduğunu anlayamadı, bu yüzden kendi güncellemesini dışarıda bırakamadı.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = Güncellemeler kuruluyor

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = Son güncellemeden sonra birkaç dakika bekleniyor

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = Toparlanıyor

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Trindle kuruluyor

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = Bu bir paket adı değil.

# Red words when the package to remove is not installed.
admin-package-not-installed = Bu paket kurulu değil.

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = Bu, fwupd'nin bildiği bir aygıt değil.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle, Tailscale'i kimin açmak istediğini anlayamıyor.

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = Engelleme zamanında başlamadı.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = Engelleme tam olarak kapalı değil: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle { $path } öğesini yerine koyamadı: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = Bu bir site adı değil.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = Böyle bir sunucu yok.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool }, ihtiyacı olan her şeyi almadan durdu, bu yüzden iş tamamlanmadı: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } başarısız oldu.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
admin-file-not-removed = Trindle { $path } dosyasını kaldıramadı: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = Hiçbir şey değişmedi, çünkü Trindle { $path } öğesini okuyamadı: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle ayrıca her şeyi eski haline getiremedi: { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = Bu süre seçenekler arasında yok.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle ev klasörünün anlık görüntülerini bulamıyor.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = Ev klasörü anlık görüntülerinin klasörünün olması gereken yerde bir dosya var.

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle kimin istediğini anlayamıyor.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = Yalnızca pkexec ile çalışır.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = Bu bir bilgisayar adı değil.

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = Bu bir paylaşılan klasör adı değil.

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = Bu bir bilgisayar adresi değil.

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = Bu bir paylaşılan klasörün yolu değil.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = Burada yalnızca kişinin kendi paylaşılan klasörleri kapatılabilir.

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = Orada açık bir paylaşılan klasör yok.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Trindle { $path } konumunu kurduğundan beri orada bir şey değişti, bu yüzden oraya hiçbir şey bağlanmadı.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path }, Trindle'ın bıraktığı gibi değil.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = Çok fazla paylaşılan klasör açık.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } kurulu değil. Debian'ın { $package } paketiyle gelir.

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle oturum açma bilgilerini okuyamadı.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle nelerin bağlı olduğunu okuyamadı: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = Bir program klasörde hâlâ bir şey kullanıyor. Programı kapatın, sonra yeniden deneyin.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = O bilgisayar yanıt vermiyor. Paylaşılan klasör oturum kapatılınca kapanır.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = Yerel ağ dışındaki bir bilgisayar için yönetici parolası gerekli.

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = Bu bir kullanıcı kimliği değil.

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle sambashare grubunu oluşturamadı.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Samba alınıyor

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = Paylaşım kuruluyor

# Red words in Settings when a sharing password is set before sharing is set up.
admin-sharing-not-set-up = Paylaşım henüz kurulmadı. Önce bir klasör paylaşın.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = Bilgisayar ağda hâlâ görünüyor: { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = Bu bir anlık görüntü numarası değil.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = Ayarlar'da alındı

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle sistemin hangi diskte olduğunu anlayamadı.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = Sistem kendi Btrfs alt biriminde olmadığı için Trindle onu bir anlık görüntüyle değiştiremez.

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle imza anahtarını { $url } adresinden alamadı.

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = O adres bir imza anahtarı göndermedi.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = { $url } adresinden gelen imzalama anahtarı bilinen anahtarla eşleşmiyor. Hiçbir şey eklenmedi.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = Hiçbir şey değişmedi, çünkü Trindle { $path } öğesini okuyamadı: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = İmza anahtarı alınıyor

# Second line of the progress while a source is added.
admin-step-adding-source = Ekleniyor ve listesi okunuyor

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle kaynağı kullanamadı. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle kaynağı kullanamadı, bu yüzden yeniden kaldırdı. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
admin-source-tailscale-operator = { $user } henüz bunu açıp kapatamaz: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle bunu { $user } için başlatamadı: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-claude-kvm = Trindle, { $user } kullanıcısının Cowork'ün gerek duyduğu sanal makineleri kullanmasına izin veremedi: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-docker = Trindle, { $user } kullanıcısının bunu parolasız kullanmasına izin veremedi: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } kuruldu, ancak Trindle kurulumunu tamamlayamadı: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = Kuruluyor

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = Bu, hazır kaynaklardan biri değil.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name }, bu tür bilgisayar ({ $arch }) için yapılmamış.

# Last line of the progress while a program is installed.
admin-step-setting-up = Kuruluyor

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = Her adres, https:// ile başlayan düz bir web adresi olmalıdır.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = Takım ve bileşenler düz sözcüklerden oluşmalıdır.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = Bu bir paket adı değil.

# First line of the progress while a source and its program are taken away.
admin-step-removing = Kaldırılıyor

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = Listeler yeniden okunuyor

# Red words in Apps when the source to remove was not added by Trindle.
admin-source-not-ours = Burada yalnızca Trindle'ın eklediği kaynaklar kaldırılabilir.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = Kaynak hâlâ duruyor: { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = { $n } numaralı anlık görüntü diskte yok.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
admin-restore-not-ready = Hiçbir şey değişmedi, çünkü Trindle anlık görüntüyü hazırlayamadı. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
admin-restore-aside = Trindle şu anki sistemi kenara alamadı: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-stranded = Şu anki sistemin adı artık { $sub } değil, { $aside } ve bilgisayar, adı yeniden { $sub } olana kadar açılmayacak: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
admin-restore-snapshots-across = Trindle anlık görüntüleri taşıyamadı: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
admin-restore-in-place = Trindle anlık görüntüyü yerine koyamadı: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle kenara alınan sistemlerin listesini güncelleyemedi: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
admin-restore-not-removed = Trindle { $names } öğesini kaldıramadı.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = Artık gerekmediği için kaldırıldı: { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = Tüm güncellemeler kurulmadı. Geri tutulanlar: { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = { $feature } kapalı, çünkü sürücüsü ({ $driver }, DKMS) yeni Linux çekirdeği için henüz derlenemiyor.

admin-driver-off = Sürücü ({ $driver }, DKMS) yeni Linux çekirdeği için henüz derlenemiyor. Ona ihtiyaç duyan özellikler kapalı.

# Said once after the drivers that are off.
admin-driver-off-rest = Çekirdek ve güncellemenin geri kalanı yüklendi.

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = sanal kamera

admin-language-in-use = { $code }, bilgisayarın açıldığı dildir, bu yüzden kaldırılamaz.

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = Kapatılacak bölünmüş kilit yavaşlaması yok.

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle bu sürücüyü bulamadı ya da bu sistem sürücüsü.

# The drive could not be closed where it was open.
admin-games-drive-busy = Sürücü kullanımda. Üzerindeki tüm dosyaları ve programları kapatıp yeniden deneyin: { $why }

# Another software change has the read-only system open.
admin-system-busy = Başka bir yazılım değişikliği sürüyor. Bittiğinde yeniden deneyin.

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = Hiçbir şey değişmedi, çünkü Trindle sistemin kilidini açamadı: { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle sistemi yeniden kilitleyemedi. Sistem bir sonraki açılışta kilitlenir: { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle /usr/local dizinini yazılabilir tutamadı: { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = Yalnızca root çalıştırabilir, pkexec ile de çalıştırılamaz.

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Btrfs gerekir.

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = Anlık görüntü yerine kondu ve bilgisayar ondan açılır. Trindle eski sistemi temizlemeyi tamamlayamadı ve bilgisayar bir sonraki açıldığında yeniden dener: { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = En fazla { $most } port açık olabilir.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle açık portların listesini kaydedemedi: { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = Güvenlik duvarı hâlâ açık: { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = Eklenti artık izin verilenlerden farklı ağ portları istiyor. Açılmaları için eklentiye yeniden izin verin.

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = Bir program yalnızca onu isteyen kişi için eklenebilir.

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = Az önce başka bir geri yükleme aynı adı kullandı. Birkaç saniye bekleyip yeniden deneyin.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle { $path } bağlantısını kesemedi: { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
        [one] 1 paylaşılan klasör yanıt vermedi, bu yüzden hâlâ bağlı. Bilgisayar kapanırken bağlantısı kesilir.
       *[other] { $n } paylaşılan klasör yanıt vermedi, bu yüzden hâlâ bağlı. Bilgisayar kapanırken bağlantıları kesilir.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle { $path } takas dosyasını kapatamadı: { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle { $path } takas dosyasını yeniden açamadı: { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path }, sistemin takas dosyalarından biri değil.

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = { $path } takas dosyası kullanılmayacak, çünkü başkaları { $why } öğesini değiştirebilir veya okuyabilir.

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle takas dosyasının şimdi nerede olduğunu bulamadı. Hazırda bekletmeden uyanma çalışmayabilir.

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = Hazırda bekletme, yeniden başlatmadan sonra yine çalışır.

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = Yonga zaten ayarlanıyor. Bitmesini bekleyin.

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = Disk parolası yanlış.

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = Çok fazla yanlış parola. Bir dakika bekleyip tekrar deneyin.

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = Yonga son açılışta diski açtı, yapılacak bir şey yok.

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = Disk, açılıştan beri değişti. Yeniden başlatıp deneyin.

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = Güvenlik yongası bulunamadı. BIOS'ta açıp tekrar deneyin.

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = Yongayı kuran araç, clevis, yüklü değil.

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = Diskte bir anahtar daha için yer yok.

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = Yonga ayarlanamadı. Disk parolayla açılmaya devam eder.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = Başlangıç dosyaları bir güncelleme dışında değişti, bu yüzden çip kurulmadı.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = Bu başlatma güncel başlangıç dosyalarını kullanmadı. Yeniden başlatın, sonra tekrar deneyin.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = BIOS, Trindle'dan önce bir diskten sürücü veya program yüklüyor, bu yüzden çip ayarlanmadı. Bunu BIOS'ta kapatın, sonra yeniden başlatın.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = Bu, Trindle'ın olağan başlatması değil, bu yüzden çip ayarlanmadı. Disk hâlâ parolasıyla açılır.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = Güvenli Önyükleme kapalı, bu yüzden çip ayarlanmadı. BIOS'ta açın, sonra yeniden başlatın.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Secure Boot anahtarları değişti, bu yüzden çip kurulmadı.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = Çip artık diski açmıyor, bu yüzden unutulan parola değiştirilemez.


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = Bilgisayar bir anlık görüntüden çalışırken önyükleme menüsü değiştirilemez. Önce normal şekilde yeniden başlatın.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = Trindle'ın değiştirebileceği bir önyükleme menüsü yok.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = Önyükleme menüsü zaten değiştiriliyor. Birazdan yeniden deneyin.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle önyükleme menüsü seçimini kaydedemedi: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = Önyükleme menüsünü oluşturmak çok uzun sürdü, bu yüzden olduğu gibi bırakıldı.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle önyükleme menüsünü oluşturamadı: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = Kurulmadı, çünkü { $list } kaldırılırdı.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = Bu, ek özelliklerden biri değil.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = Kaldırılmadı, çünkü { $list } da kaldırılırdı.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = { $place } kaldırılamadı: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = { $name } kullanıcısının ana klasörü kendisine ait değil, bu yüzden içindeki Flatpak verileri bırakıldı.

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = { $name } kullanıcısının ana klasörü açılamadı, bu yüzden içindeki Flatpak verileri bırakıldı: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = Wi-Fi sürücüsünün kopyası bilgisayarda yok.

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = Kurulmadı, çünkü { $path } değiştirilmiş olabilir.

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = Kurulmadı, çünkü Wi-Fi sürücüsünün kopyası bozuk.

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = Kurulmadı, çünkü internetten { $list } da gerekirdi.

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = Wi-Fi sürücüsünün kopyası başka bir Linux çekirdeği için. Bir kablo ya da USB ile bir telefon bağlayın, sonra Daha fazla'yı açın.

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Wi-Fi sürücüsü geçerli çekirdek için derlenemiyor, bu yüzden yeniden kaldırıldı.

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = Secure Boot açıkken sürücü yalnızca Trindle kurulduktan sonra çalışır. Trindle'ı kurun, sonra sürücüyü orada kurun.

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = Yalnızca harf ve rakam kullanın, en çok 64.

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = Sürücünün anahtarı bilgisayarda yok. Önce sürücüyü kurun.

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = Trindle'ın değiştirebileceği sıkıştırılmış bellek yok.

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = Sıkıştırılmış bellek açılamadı: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = Sıkıştırılmış bellek kapatılamadı: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = Bir güvenlik güncellemesi { $seconds } saniye sonra hâlâ kuruluyordu, bu yüzden bilgisayar daha fazla beklemeden kapandı.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Flatpak uygulamaları açık: { $list }. Önce bunları kapatın, sonra Flatpak'i kapatın.

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = Bu paketler Flatpak kurulmadan önce bilgisayarda yoktu ve hâlâ duruyor: { $list }.

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Flatpak kurulmadan önceki paketlerin saklanan listesi okunamadı, bu yüzden geride kalanlar denetlenmedi: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = içine bir sürücü ya da paylaşım bağlanmış

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = Hiçbir şey güncellenmedi. Güncelleme kaynakları okunamadı.

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = PIN 6 ile 12 basamak arasında olmalı.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } oturum açamaz, bu yüzden Trindle bir şeyi değiştirmedi.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = Otomatik oturum açma ayarlanamadı. Oturum açma ekranının ayarları eksik.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = Otomatik oturum açma zaten başka şekilde ayarlanmış, bu yüzden Trindle bir şeyi değiştirmedi.

admin-cache-changed = { $path } içindeki dosyalar kopyalanırken değişti, bu yüzden hiçbir şey taşınmadı.
admin-cache-kept = { $path } korundu: içindeki her şey yeni klasörde değil.
admin-cache-refused = { $path } olduğu gibi bırakıldı: bir bağlantı, bir bağlama noktası ya da kişinin kendi klasörü değil.
admin-cache-failed = { $name } önbelleği alt birime çevrilmedi: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = PIN yanlış.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = Yeni parola çalışıyor. Eskisi kaldırılamadı.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = Başlangıç dosyaları kurulu paketlerle eşleşmiyor, bu yüzden hiçbir şey onarılmadı.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = Yedek başlangıç klasöründe başka bir sistemin önyükleyicisi var, bu yüzden hiçbir şey onarılmadı.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = BIOS önce Trindle dışında bir şeyi başlatıyor, bu yüzden hiçbir şey onarılmadı.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = BIOS, Trindle'dan önce bir diskten sürücü veya program yüklüyor, bu yüzden hiçbir şey onarılmadı.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = Başlangıç dosyaları bir anlık görüntüden onarılamaz. Önce normal şekilde yeniden başlatın.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = Daha önce kullanılmamış bir bilgisayar için yönetici parolası gerekli.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = Aygıt gösterildikten sonra değişti. Hiçbir şey eşleştirilmedi.

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = Bağlı tek klavye. Önce başka bir klavye bağlayın.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = Önce aygıtı eşleştirme moduna alın. Hiçbir şey kaldırılmadı.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = Eşleştirme kodunu gösterecek ekran yok. Hiçbir şey kaldırılmadı.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = Bluetooth başka programlara açık. Hiçbir şey eşleştirilmedi.
