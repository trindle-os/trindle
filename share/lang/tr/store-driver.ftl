store-driver-head = { $name } bir sürücü ya da arka plan hizmeti içeriyor, bu yüzden korumalı alanda çalışamaz.
store-driver-install = Kur
store-driver-ask = { $name } tüm bilgisayar için kurulsun mu?
store-driver-warning-driver = Bir sürücü içeriyor, bu yüzden korumalı alanda çalışamaz. Sistemin bir parçası olur ve bu bilgisayardaki her şeyi okuyabilir, değiştirebilir ve silebilir. Hatalı bir sürücü bilgisayarın açılmasını engelleyebilir.
store-driver-warning-service = Bir arka plan hizmeti içeriyor, bu yüzden korumalı alanda çalışamaz. Sistemin bir parçası olur ve bu bilgisayardaki her şeyi okuyabilir, değiştirebilir ve silebilir.
store-driver-warning-both = Bir sürücü ve bir arka plan hizmeti içeriyor, bu yüzden korumalı alanda çalışamaz. Sistemin bir parçası olur ve bu bilgisayardaki her şeyi okuyabilir, değiştirebilir ve silebilir. Hatalı bir sürücü bilgisayarın açılmasını engelleyebilir.
store-driver-row-file = Dosya
store-driver-row-holds = İçerdikleri
store-driver-row-also = Ayrıca kurulanlar
store-driver-row-removes = Kaldırılanlar
store-driver-row-snapshot = Anlık görüntü
store-driver-row-updates = Güncellemeler
store-driver-updates-none = Yok
store-driver-updates-source = Kendi kaynağından
store-driver-also =
    { $count ->
        [0] Hiçbir şey
        [one] Debian'dan { $count } paket
       *[other] Debian'dan { $count } paket
    }
store-driver-nothing = Hiçbir şey
store-driver-snapshot-made = Önce alınır
store-driver-snapshot-none = Kullanılamıyor
store-driver-holds-driver = Sürücü
store-driver-holds-service = Arka plan hizmeti
store-driver-holds-startup = Başlangıç betikleri
store-driver-holds-kernel = Çekirdek parçası
store-driver-holds-source = Yazılım kaynağı
store-driver-holds-key = İmzalama anahtarı
store-driver-holds-setuid = Yönetici programı: { $file }
store-driver-holds-sudo = Sudo kuralı: { $file }
store-driver-holds-polkit = İzin kuralı: { $file }
store-driver-holds-cron = Zamanlanmış görev: { $file }
store-driver-holds-more = { $count } tane daha
store-driver-cancel = İptal
store-driver-go = Kur
store-driver-reading = Paket okunuyor…
store-driver-installing = Kuruluyor
store-driver-installed = { $name } tüm bilgisayar için kuruldu.
store-driver-restart = Tamamlamak için yeniden başlatın.
store-driver-secure-key = Secure Boot açıkken bu sürücü, bu bilgisayarın sürücü anahtarı onaylanana kadar yüklenmez.
store-driver-secure-module = Secure Boot açıkken bu sürücü yüklenmeyebilir.
store-driver-no-snapshot = Anlık görüntü alınamadı. Onsuz kurulsun mu?
store-driver-changed = Kurulacaklar değişti. Yeniden gözden geçirin.
store-driver-row-driver = Sürücü, tüm bilgisayar için
store-driver-row-service = Hizmet, tüm bilgisayar için
store-driver-row-both = Sürücü ve hizmet, tüm bilgisayar için
store-driver-row-half = Tamamlanmadı
store-driver-uninstall = Yüklemeyi kaldır
store-driver-stays = Kalacak: { $what }
store-driver-stays-headers = Linux başlıkları
store-driver-removed = Kaldırıldı: { $what }
store-driver-un-ask = { $name } kaldırılsın mı?
store-driver-un-driver =
    { $count ->
        [0] Sürücü kaldırılır. Ardından bilgisayarın yeniden başlatılması gerekir.
        [one] Sürücü ve onunla kurulan { $count } paket kaldırılır. Ardından bilgisayarın yeniden başlatılması gerekir.
       *[other] Sürücü ve onunla kurulan { $count } paket kaldırılır. Ardından bilgisayarın yeniden başlatılması gerekir.
    }
store-driver-un-both =
    { $count ->
        [0] Sürücü ve arka plan hizmeti kaldırılır. Ardından bilgisayarın yeniden başlatılması gerekir.
        [one] Sürücü, arka plan hizmeti ve onunla kurulan { $count } paket kaldırılır. Ardından bilgisayarın yeniden başlatılması gerekir.
       *[other] Sürücü, arka plan hizmeti ve onunla kurulan { $count } paket kaldırılır. Ardından bilgisayarın yeniden başlatılması gerekir.
    }
store-driver-un-service =
    { $count ->
        [0] Arka plan hizmeti kaldırılır.
        [one] Arka plan hizmeti ve onunla kurulan { $count } paket kaldırılır.
       *[other] Arka plan hizmeti ve onunla kurulan { $count } paket kaldırılır.
    }
store-driver-not-offered = Dosya, sürücü ya da arka plan hizmeti içermiyor.
store-driver-unreadable = Paket okunamadı.
store-driver-bad-path = Paket, kendi yerinin dışına çıkan bir dosya yolu içeriyor.
store-driver-arch = Paket { $arch } bilgisayarlar için.
store-driver-trindle = Paket Trindle'ın bir parçası.
store-driver-essential = Paket kendini temel olarak tanımlıyor.
store-driver-debian-name = Debian'da { $name } adlı bir paket var.
store-driver-no-lists = Debian paketlerinin listesi yok. Önce güncellemeleri denetleyin.
store-driver-removes-needed = Bilgisayarın ihtiyaç duyduğu { $name } kaldırılırdı.
store-driver-changes-needed = Daha yeni bir { $name } gerekiyor. Önce bilgisayarı güncelleyin.
store-driver-replaces = { $name } yerine geçiyor.
store-driver-downgrade = Paketlerin daha eski sürümleri kurulurdu.
store-driver-elsewhere = Debian'dan olmayan { $name } gerekiyor.
store-driver-overwrites = { $file } üzerine yazılırdı.
store-driver-diverts = Başka bir paketin dosyalarını kenara alıyor.
store-driver-apt = Kurulamaz: { $why }
store-driver-not-regular = Dosya teslim edilemedi.
store-driver-too-big = Paket çok büyük.
store-driver-not-same = Dosya, gösterilen dosya değil.
store-driver-snapshot-failed = Anlık görüntü alınamadı.
store-driver-failed = { $name } kurulamadı ve yeniden kaldırıldı.
store-driver-build = Sürücü bu bilgisayar için derlenemedi, bu yüzden yeniden kaldırıldı.
store-driver-stuck = { $name } yalnızca kısmen kurulu. Kurulu sayfasından kaldırın.
store-driver-diverted = { $name } sistem dosyalarını kenara aldı, bu yüzden yeniden kaldırıldı.
store-driver-not-listed = Bu, bir dosyadan kurulmadı.
store-driver-other-version = Kurulu sürüm değişti, bu yüzden kaldırılmadı.
store-driver-takes-more = Kaldırılırsa { $name } de kaldırılır.
store-driver-left = Kendi kaldırma adımları başarısız oldu ve atlandı. Bazı dosyaları kalmış olabilir.
polkit-step-driver-take = Bir sürücü paketini okuma
polkit-step-driver-install = { $file } dosyasından { $name } tüm bilgisayar için kurulsun ({ $code })
polkit-step-driver-remove = { $name } tüm bilgisayardan kaldırılsın
store-driver-snapshot-name = { $name } kurulmadan önce
