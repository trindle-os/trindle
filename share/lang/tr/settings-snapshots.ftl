
# machine translated (Turkish), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Anlık görüntüler

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = anlık görüntü anlık görüntüler snapshot geri yükle geri al yedek güncelleme bozuldu btrfs snapper önyükleme menüsü grub önceki sürümler eski sürüm silinen dosya geri koy kurtar ev kopyalar klasörü günlük gizli dosyalar nokta dosyaları

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = Disk neredeyse dolu olduğu için Trindle anlık görüntü almadı.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = bugün saat { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = dün saat { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = { $date } tarihinde

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = Bilgisayar yeniden başlatılamadı. Bunun yerine halkadan yeniden başlatın.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = Bilgisayar yeniden başlatılamadı. Bunun yerine çubuktan yeniden başlatın.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = Anlık görüntü alınıyor

# Said beside the set aside line while the space is freed.
settings-snap-freeing = Boşaltılıyor…

# Said beside the set aside line once the space is freed.
settings-snap-freed = Boşaltıldı

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = Geri yükleniyor

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = Bir sonraki yeniden başlatmada sistem { $n } numaralı anlık görüntüye döner. O zamandan beri yapılan değişiklikler bir kenara ayrılır, kaybolmaz.

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = Siliniyor

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = Silindi

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = Parola bekleniyor…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = Her gün bir anlık görüntü alınır

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = Artık anlık görüntü alınmaz

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Saklanır

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = Siliniyor

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = Silindi

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] Henüz anlık görüntü yok
        [one] Bir anlık görüntü
       *[other] { $n } anlık görüntü
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = İlki bir gün içinde alınır.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = { $size } yer kaplıyorlar, ölçüm zamanı: { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Hepsini sil

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Ev klasörü anlık görüntüleri

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Bilgisayardaki herkesin ev klasörünün tamamının, .config gibi gizli klasörler dahil, günde bir anlık görüntüsünü alır. Her anlık görüntü seçilen gün sayısı kadar saklanır, sonra kaldırılır. Folders herhangi bir dosyanın eski bir sürümünü ya da yanlışlıkla silinen bir dosyayı geri getirebilir: dosyaya sağ tıklayıp Eski sürümler'i seçin. Herkes yalnızca o gün görebildiğini görür, bu yüzden özel ev klasörleri özel kalır. Başkalarının açabildiği bir dosya, o anlık görüntü kaldırılana kadar onun içinde onlara açık kalır. Kendi diskinde duran bir ev klasörü dahil edilmez. Bu anlık görüntüler sistemin anlık görüntülerinden ayrıdır. Disk alanı kullanırlar: silinen ya da değiştirilen bir dosya, onu tutan son anlık görüntü kaldırılana kadar yer kaplar. Onları silmek yeri herkes için hemen boşaltır ve geri alınamaz. Disk neredeyse doluyken anlık görüntü alınmaz. Buradaki herhangi bir şeyi değiştirmek için yönetici parolası gerekir.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Ev klasörünün günlük anlık görüntüsü

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Her ev klasörünün tamamı, gizli klasörler de, günde bir kez. { $time } saklanır.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Anlık görüntüleri saklama süresi

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Saklama süresi

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Anlık görüntüler denetleniyor…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = Anlık görüntüler okunamadı.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = { $n } numaralı anlık görüntüden başlatıldı, bu yüzden şimdi yapılan hiçbir şey saklanmaz.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n } anlık görüntü, { $when } alındı.
       *[other] { $n } anlık görüntü. En yenisi { $when } alındı.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = Henüz anlık görüntü yok. Her yazılım değişikliğinden önce bir tane alınır.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, silinene kadar saklanır

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Anlık görüntüyü geri yükle

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Anlık görüntüyü sil

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = Şimdi yeniden başlat

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = Henüz kurulmadı.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Anlık görüntüler kurulu değil. trindle paketini yeniden kurmak onları kurar: sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = başka bir tür

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Anlık görüntüler için Btrfs gerekir. Sistem { $fs } kullanıyor.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Anlık görüntüler için Btrfs gerekir. Sistem { $fs } kullanıyor. Debian'ı kurarken sistem için Btrfs'yi seçin.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = Anlık görüntü yok

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = Anlık görüntü yok

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = Anlık görüntü yok

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Yükleniyor…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = Anlık görüntüler okunamadı

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = Henüz yok

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Şimdi anlık görüntü al

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Önce normal şekilde yeniden başlatın.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] Geri yüklemeden sonra kenara ayrılmış bir eski sistem
       *[other] Geri yüklemelerden sonra kenara ayrılmış { $n } eski sistem
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Sil

# Heading of the card for taking a snapshot.
settings-snap-take-one = Yeni anlık görüntü

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = { $n } numaralı anlık görüntüden başlatıldı

# Under the Started from snapshot heading.
settings-snap-nothing-kept = Değişiklikler saklanmaz.

# Heading of a line on the Before restoring card.
settings-snap-files-too = Anlık görüntülerdeki kişisel dosyalar

# Heading of the card about what to know before restoring.
settings-snap-before = Geri yüklemeden önce

# Help text of the Before restoring card (the information button).
settings-snap-before-about = Bir anlık görüntüden başlatıldı, bu yüzden şimdi yapılan hiçbir şey saklanmaz. Sistemi olduğu gibi tutmak için listede yanındaki Anlık görüntüyü geri yükle düğmesine tıklayın, sonra yeniden başlatın. Ev klasörü sistemin bir parçası olabilir. Öyleyse geri yükleme kişisel dosyaları da eski haline döndürür, bu yüzden önce yeni olan her şeyi güvenli bir yere kopyalayın.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = Sistem dosyaları kilitli

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Kilitli

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Kilidi açık
