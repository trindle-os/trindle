
# machine translated (Indonesian), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Snapshot

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = snapshot snapshots pulihkan batalkan kembalikan cadangan backup pembaruan rusak btrfs snapper menu boot grub versi sebelumnya lebih lama file terhapus salinan restore undo rollback folder beranda harian tersembunyi titik hidden dot files daily home

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = Trindle tidak mengambil snapshot karena disk hampir penuh.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = hari ini pukul { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = kemarin pukul { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = pada { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = Tidak dapat memulai ulang komputer. Mulai ulang dari ring.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = Tidak dapat memulai ulang komputer. Mulai ulang dari Bilah.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = Membuat snapshot

# Said beside the set aside line while the space is freed.
settings-snap-freeing = Membebaskan…

# Said beside the set aside line once the space is freed.
settings-snap-freed = Dibebaskan

# SAFETY: needs a human review before it ships
# Said beside a snapshot while it is restored.
settings-snap-restoring = Memulihkan

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = Setelah mulai ulang berikutnya, sistem kembali ke snapshot { $n }. Perubahan sejak itu disisihkan, tidak hilang.

# SAFETY: needs a human review before it ships
# Said beside a snapshot while it is deleted.
settings-snap-deleting = Menghapus

# SAFETY: needs a human review before it ships
# Said beside a snapshot once it is deleted.
settings-snap-deleted = Dihapus

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = Menunggu kata sandi…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = Satu snapshot diambil setiap hari

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = Tidak ada snapshot lagi

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Disimpan

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = Menghapus

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = Dihapus

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] Belum ada snapshot
       *[other] { $n } snapshot
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = Salinan pertama dibuat dalam sehari.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = Memakan { $size }, diukur { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Hapus semua

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Snapshot folder beranda

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Mengambil satu snapshot sehari dari seluruh folder beranda setiap orang di komputer, termasuk folder tersembunyi seperti .config. Setiap snapshot disimpan selama jumlah hari yang dipilih, lalu dihapus. Folders dapat mengembalikan versi lama file apa pun, atau file yang terhapus karena salah: klik kanan file itu dan pilih Versi sebelumnya. Setiap orang hanya melihat apa yang dapat dilihatnya pada hari itu, jadi folder beranda pribadi tetap pribadi. File yang dapat dibuka orang lain tetap terbuka bagi mereka dalam snapshot itu sampai dihapus. Folder beranda di disk tersendiri tidak disertakan. Snapshot ini terpisah dari snapshot sistem. Snapshot memakai ruang disk: file yang dihapus atau diubah tetap memakan ruang sampai snapshot terakhir yang menyimpannya dihapus. Menghapusnya langsung membebaskan ruang untuk semua orang dan tidak dapat dibatalkan. Tidak ada snapshot yang diambil saat disk hampir penuh. Kata sandi administrator diperlukan untuk mengubah apa pun di sini.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Snapshot harian folder beranda

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Setiap folder beranda secara utuh, termasuk folder tersembunyi, sekali sehari. Disimpan selama { $time }.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Simpan snapshot selama

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Lama penyimpanan

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Memeriksa snapshot…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = Snapshot tidak dapat dibaca.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = Dimulai dari snapshot { $n }, jadi apa pun yang dilakukan sekarang tidak disimpan.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
       *[other] { $n } snapshot. Yang terbaru dibuat { $when }.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = Belum ada snapshot. Satu dibuat sebelum setiap perubahan perangkat lunak.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, disimpan sampai dihapus

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Pulihkan snapshot

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Hapus snapshot

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = Mulai ulang sekarang

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = Belum disiapkan.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Snapshot belum disiapkan. Memasang ulang paket trindle akan menyiapkannya: sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = jenis lain

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Snapshot memerlukan Btrfs. Sistem menggunakan { $fs }.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Snapshot memerlukan Btrfs. Sistem menggunakan { $fs }. Pilih Btrfs untuk sistem saat memasang Debian.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = Tidak ada snapshot

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = Tidak ada snapshot

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = Tidak ada snapshot

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Memuat…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = Snapshot tidak dapat dibaca

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = Belum ada

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Buat snapshot sekarang

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Mulai ulang secara normal dulu.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
       *[other] { $n } sistem lama disisihkan setelah pemulihan
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Hapus

# Heading of the card for taking a snapshot.
settings-snap-take-one = Snapshot baru

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = Dimulai dari snapshot { $n }

# Under the Started from snapshot heading.
settings-snap-nothing-kept = Perubahan tidak akan disimpan.

# Heading of a line on the Before restoring card.
settings-snap-files-too = File pribadi dalam snapshot

# Heading of the card about what to know before restoring.
settings-snap-before = Sebelum memulihkan

# Help text of the Before restoring card (the information button).
settings-snap-before-about = Dimulai dari snapshot, jadi apa pun yang dilakukan sekarang tidak disimpan. Untuk mempertahankan sistem seperti sekarang, klik Pulihkan snapshot di sebelahnya dalam daftar, lalu mulai ulang. Folder Home mungkin bagian dari sistem. Jika demikian, memulihkan juga mengembalikan file pribadi ke keadaan semula, jadi salin dulu semua yang baru ke tempat yang aman.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = File sistem terkunci

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Terkunci

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Tidak terkunci
