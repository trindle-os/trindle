
# machine translated (Turkish), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = { $app } için izinler

# Under the list of switches in the permission window when all start off.
store-ask-above-off = Henüz hiçbir şeye izin verilmedi

# Tip of the button that turns every switch on.
# SAFETY: needs a human review before it ships
store-ask-allow-all = Hepsine izin ver

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = Seçimleri koru
store-first-title = { $app } için izin verilenler
store-first-asks = Önce sorar
store-first-may-record = Kullanılabilir
store-first-next = Bir sonraki açılıştan itibaren
store-first-close = Kapat
store-mic-asks = { $app } mikrofonu kullansın mı?
store-mic-late = { $app } artık beklemiyor. İzin verildikten sonra { $app } içinde yeniden denenmeli.
store-mic-never = Asla izin verme
store-mic-allow = İzin ver
store-mic-always = Her zaman izin ver
store-sandbox-did-not-open = { $app } korumalı alanında açılmadı
store-sandbox-off-can = Korumalı alan kapalıyken { $app } bu hesaptaki her şeyi okuyabilir, değiştirebilir ve silebilir, başka uygulamalara verilen izinleri de değiştirebilir.
store-sandbox-on-may-not = Açık kalırsa { $app } açılmayabilir.
store-sandbox-turn-off = Korumalı alan kapatılsın mı?
store-sandbox-flathub-can = Flatpak'in izin verebileceği her şey verilirse, { $app } bu hesaptaki her şeyi okuyabilir, değiştirebilir ve silebilir, başka uygulamalara verilen izinleri de değiştirebilir. Bu, korumalı alanın hiç olmamasıyla aynı şey değildir ve yeterli olmayabilir.
store-sandbox-flathub-may-not = Bu izin olmadan { $app } açılmayabilir.
store-sandbox-flathub-allow = Flatpak'in izin verebileceği her şeye izin verilsin mi?
store-sandbox-from-flathub = { $app }, Flathub'dan
store-sandbox-no = Hayır
store-sandbox-yes = Evet
store-sandbox-not-saved = Kaydedilmedi
store-sandbox-from-debian = { $package } { $version }, Debian'dan
store-sandbox-from-github = { $package } { $version }, github.com/{ $repo } adresinden
store-sandbox-from-file = { $package } { $version }, bir dosyadan
store-sandbox-from-image = { $file }, bir dosyadan
store-sandbox-where = Korumalı alanı Ayarlar, İzinler'den kapatılabilir.
store-sandbox-flathub-where = Ayarlar, İzinler'den daha fazlasına izin verilebilir.
store-boxed-not-there = { $app } bu bilgisayarda yok
store-boxed-not-there-package = Kaldırılmış, ama başlatıcısı geride kalmış.
store-boxed-not-there-file = Dosyası artık yok: { $file }
store-boxed-did-not-open = { $app } açılmadı
store-boxed-part-missing = Gereken bir şey eksik.
store-boxed-older-off = { $app } eski tür pencerelerine ihtiyaç duyabilir
store-boxed-older-off-where = Bunlar Ayarlar, İzinler'de bu uygulama için kapalı.
store-boxed-files-refused = { $n ->
        [one] { $app } uygulamasına { $n } dosya verilmedi
       *[other] { $app } uygulamasına { $n } dosya verilmedi
    }
store-boxed-files-refused-why = Bağlantılar ve sistem dosyaları ona asla verilmez.
store-boxed-no-bus = { $app } eksik parçalarla açıldı
store-boxed-no-bus-why = Dosya penceresi, tepsi simgesi ve bildirimleri çalışmayacak.
store-boxed-launchers-left = Başka bir program aynı ada sahip olduğu ya da kutuda çalışamadığı için uygulamalara eklenmedi: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } bir bağlantıyı açamadı
store-link-no-browser = Seçili tarayıcı yok. Ayarlar, Varsayılan uygulamalar'dan seçilebilir.
store-link-no-mail = Seçili e-posta uygulaması yok. Ayarlar, Varsayılan uygulamalar'dan seçilebilir.
store-link-no-app = { $kind } bağlantılarını açan uygulama yok.
store-link-not-started = { $opener } başlamadı.
store-link-kind = O tür bağlantılar korumalı alandan açılmaz.
store-link-many = Aynı anda çok fazla bağlantı.
store-link-asks = { $app }, { $opener } uygulamasını açmak istiyor
store-link-open = Aç
