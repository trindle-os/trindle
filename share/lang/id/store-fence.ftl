
# machine translated (Indonesian), not yet reviewed by a person.

# Red words under the box that names a program for the fence when the name cannot be used.
store-fence-bad-name = Itu bukan nama program yang dapat dipakai Trindle.

# Red words when a fence setting could not be written to its file.
store-fence-not-saved = Tidak dapat disimpan.

# Red words when the folder chosen to share does not exist.
store-fence-no-folder = Pilih folder yang ada.

# Red words when the whole home folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-whole-home = Seluruh folder beranda tetap pribadi.

# Red words when a folder that holds the home folder is chosen to share.
store-fence-holds-home = Folder memuat folder beranda, jadi tetap pribadi.

# Red words when a folder outside the home folder is chosen to share.
store-fence-outside-home = Hanya folder di dalam folder beranda yang dapat dibagikan.

# Red words when a hidden folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-hidden = Folder tersembunyi selalu tetap pribadi.

# Red words when a folder that keeps passwords or mail is chosen to share.
store-fence-passwords = Folder berisi kata sandi atau surel, jadi tetap pribadi.

# Red words when a program has no folder of settings of its own to use.
store-fence-no-settings = Program itu tidak memiliki folder pengaturan yang dapat dipakai.

# Red words under the box that names a site AI programs may reach, when the name is not one.
store-fence-bad-site = Ketik nama situs, seperti api.example.com, atau *.example.com untuk setiap situs di bawah nama itu.

# Red words under the box that names a computer AI programs may reach by ssh, when the name is not one.
store-fence-bad-computer = Ketik nama komputer, seperti nas.local.

# Red words under the box of settings for AI programs, when a line is not NAME=value.
store-fence-bad-env = Tulis masing-masing sebagai NAME=nilai.

# Red words under the box of settings for AI programs, when a name has no capitals.
store-fence-bad-env-capitals = Tulis masing-masing sebagai NAME=nilai, dengan huruf kapital.

# Words above the question when an AI program asks to use a folder.
store-fence-ask-share = Sebuah program AI meminta memakai folder. Saat ini program itu tidak dapat melihatnya.

# Words above the question when an AI program asks to run something as the administrator.
store-fence-ask-admin = Sebuah program AI meminta menjalankan perintah sebagai administrator. Perintah akan berjalan di luar pagar dan dapat melihat semua yang dapat dilihat akun.

# Small heading of the window that asks about an AI program.
store-fence-ai-program = Program AI

# Words beside the switch that lets an AI program only read a folder, and the switch's spoken name.
store-fence-read-only = Hanya baca

# Note under the question about a folder.
store-fence-sees-next = Program melihat folder mulai saat dijalankan berikutnya.

# Tip of the round button that refuses a folder.
# SAFETY: needs a human review before it ships
store-fence-no = Batal

# Tip of the round button that shares a folder until the session ends.
store-fence-share-session = Bagikan untuk sesi

# Main button that shares a folder for good.
# SAFETY: needs a human review before it ships
store-fence-share-always = Selalu bagikan

# Tip of the round button that refuses to run something as the administrator.
# SAFETY: needs a human review before it ships
store-fence-dont-allow = Jangan izinkan

# Main button that lets something run as the administrator.
# SAFETY: needs a human review before it ships
store-fence-allow = Izinkan

# Said to an AI program: the command it asked to run as administrator is too long to show in full.
store-fence-ask-too-long = Perintah itu terlalu panjang untuk ditampilkan utuh, jadi Trindle tidak menjalankannya.

# Said to an AI program: another request is waiting for the person to answer.
store-fence-ask-busy = Permintaan lain sedang menunggu jawaban.

# Said to an AI program: the person did not allow its command.
store-fence-ask-refused = Permintaan tidak diizinkan.

# Said to an AI program that asked for a program the fence does not offer. { $name } is its name.
store-fence-not-here = { $name } tidak tersedia di dalam pagar.

# Said to an AI program: the command it asked for could not be started outside the fence.
store-fence-not-started = Trindle tidak dapat menjalankannya di luar pagar.

# Said to an AI program that asked to share a folder without giving its full path.
store-fence-share-path = Berikan path lengkap folder.

# Said to an AI program: the person did not share the folder it asked for.
store-fence-share-refused = Folder tidak dibagikan.

# Said to an AI program: the folder it asked for is shared.
store-fence-shared = Dibagikan. Folder tersedia mulai saat program dijalankan berikutnya.

# Said to an AI program that asked for ssh without naming a computer.
store-fence-ssh-name = Sebutkan komputer yang akan dihubungi.

# Said to an AI program that asked for ssh to a name that is not a computer ssh may reach from the fence.
store-fence-ssh-bad = Program AI di dalam pagar tidak dapat menjangkau komputer itu dengan ssh.

# Said to an AI program: the ssh key for AI programs could not be made. { $why } is the reason.
store-fence-key-failed = Trindle tidak dapat membuat kunci untuk program AI: { $why }

# Said to an AI program that asked to run something as administrator without naming a command.
store-fence-sudo-name = Sebutkan perintah yang akan dijalankan.

# Printed by a stand-in command inside the fence when the fence cannot reach the outside. { $name } is the command.
store-fence-stand-in-gone = { $name } tidak tersedia.

# Printed by a stand-in command inside the fence for a command it does not offer. { $name } is the command.
store-fence-stand-in-outside = { $name } tidak tersedia di dalam pagar. Minta agar dijalankan di luar.

# Printed by a stand-in command inside the fence when its line to the outside is missing. { $name } is the command.
store-fence-stand-in-line = { $name }: Trindle tidak dapat menjangkau pagar untuk mengirim permintaan.

# Printed by a stand-in command inside the fence when its request could not be sent. { $name } is the command.
store-fence-stand-in-unsent = { $name }: permintaan tidak terkirim.

# Printed when the kernel refused the fence's file limits. { $why } is the kernel's reason.
store-fence-landlock = Pagar tidak dapat mengunci foldernya: { $why }

# Printed when the fence could not start. { $why } is the reason.
store-fence-start-sockets = Pagar tidak dapat dimulai: { $why }.

# Printed when the fence could not make a private home. { $path } is the folder, { $why } the reason.
store-fence-start-home = Pagar tidak dapat dimulai: { $path }: { $why }

# Printed when an AI program starts in a folder it cannot see.
store-fence-private = Folder bersifat pribadi bagi program AI. Agar sebuah program dapat bekerja di folder, bagikan folder itu di Pengaturan, Program AI.

# Printed when the fence could not start because its system call filter could not be made.
store-fence-start-filter = Pagar tidak dimulai karena Trindle tidak dapat menyiapkan filter keamanannya.

# Printed when the fence could not start because its network limit could not be set up.
store-fence-start-net = Pagar tidak dapat dimulai: batas jaringan tidak dapat disiapkan.

# Printed when the fence could not start because bubblewrap would not run. { $why } is the reason.
store-fence-start-bwrap = Pagar tidak dimulai karena bubblewrap tidak dapat berjalan: { $why }

# Printed when the program asked for is not found outside the fence. { $name } is its name.
store-fence-not-found = { $name } tidak ada di komputer di luar pagar.
# Printed when the fence could not start because the kernel is too old.
store-fence-kernel-old = kernel lebih lama dari Linux 6.12
# Reply to an AI program whose request header is too long.
store-fence-head-long = Header permintaan terlalu panjang.
# Reply to an AI program that asks for anything but a secure connection.
store-fence-https-only = Pagar hanya mengizinkan koneksi aman (https) ke host yang terdaftar.
# Reply to an AI program whose host and port cannot be read.
store-fence-bad-target = Host dan port tidak valid.
# Reply to an AI program asking for a host that is not on the list. { $host } is the host.
store-fence-host-refused = { $host } tidak ada di daftar host yang diizinkan. Tambahkan di Pengaturan, Program AI.
# Reply to an AI program when a listed host cannot be reached. { $host } is the host.
store-fence-host-unreachable = Trindle tidak dapat menjangkau { $host }.
# Reply to an AI program using an ssh option the fence does not allow. { $name } is the option.
store-fence-ssh-option = Opsi ssh { $name } tidak diizinkan di dalam pagar.
# Reply to an AI program using an ssh flag with no value. { $flag } is the letter.
store-fence-ssh-needs-value = Opsi ssh -{ $flag } memerlukan nilai.
# Reply to an AI program using an ssh flag with a value that is not allowed.
store-fence-ssh-flag-value = Opsi ssh -{ $flag } { $value } tidak diizinkan di dalam pagar.
# Reply to an AI program using an ssh flag that is not allowed. { $flag } is the letter.
store-fence-ssh-flag = Opsi ssh -{ $flag } tidak diizinkan di dalam pagar.
# Reply to an AI program asking ssh to reach a computer that is not on the list.
store-fence-ssh-host-refused = { $host } tidak ada di daftar komputer yang diizinkan. Tambahkan di Pengaturan, Program AI.
# Reply to an AI program using a sudo option the fence does not allow. { $kind } is the command, { $option } the option.
store-fence-sudo-option = { $kind } { $option } tidak tersedia di dalam pagar.

# Printed once for each shared folder that is gone, or has a link on the way, when an AI program starts.
store-fence-share-left-out = Sebuah folder bersama tidak dapat dibuka dengan aman, jadi folder itu tidak disertakan.
