# machine translated (Indonesian), not yet reviewed by a person.

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = Program AI

# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ai program claude codex cursor gemini aider agen pagar sandbox pribadi folder bagikan ssh kunci token sudo

# Headline of the AI programs page.
settings-ai-note = Pagar menjauhkan program AI dari berkas pribadi. Misalnya, pagar mencegah program yang telah ditipu mengumpulkan laporan rekening bank lalu mengirimkannya keluar. Perlindungan terbatas dan bukan jaminan. Sesuatu masih bisa lolos jika program gigih, jika perangkat lunak komputer memiliki cacat, atau jika permintaan disetujui atau folder dibagikan.

# Red words when a change to the fence could not be made.
settings-ai-not-changed = Tidak dapat mengubah pengaturan. Coba lagi.

# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = Tersimpan

# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = Pilih folder untuk dibagikan

# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = Tidak dapat membuat kunci. Coba lagi.

# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = Hanya situs terdaftar

# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = Lepas situs

# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com

# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = Tambah situs

# Heading of the line for adding a site.
settings-ai-add-site = Tambah situs

# Heading of the card that limits the network of AI programs.
settings-ai-network = Jaringan

# Help text of the Network card (the information button).
settings-ai-network-about = Saat mati, program AI memakai jaringan seperti biasa. Saat hidup, program hanya dapat menjangkau situs di bawah lewat https, dan pagar tidak punya jaringan sendiri. Alat sebuah program harus memakai pengaturan proksi yang diberikan kepadanya. Tambahkan situs layanan AI, dan sumber paket apa pun yang diperlukan pemasangan.

# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = Tetap dipagari

# Under the fence switch when it is off.
settings-ai-fence-off = Pagar mati. Program AI sekarang dapat melihat semua yang dapat dilihat pengguna.

# Heading of the card with the fence switch.
settings-ai-the-fence = Pagar

# Help text of The fence card (the information button).
settings-ai-fence-about = Program AI tetap dapat memakai sistem. Sebagai ganti folder beranda, program mendapat folder pribadi yang kosong, yang disimpan di antara pemakaian. Hanya folder yang dibagikan yang muncul di dalamnya. Program tidak dapat melihat program lain, sesi, kunci, atau kata sandi. Program yang dijalankan dengan cara lain, bukan lewat nama di daftar, tidak dipagari.

# Label of the switch that fences one AI program: its name is { $name }.
# SAFETY: needs a human review before it ships
settings-ai-fence-name = Pagari { $name }

# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = Lepas { $name }

# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = Pakai folder yang ada untuk { $name }

# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = Pakai folder yang ada

# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude

# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = Tambah program

# Help text of the AI programs card (the information button).
settings-ai-programs-about = Program dimulai di dalam pagar. Jika Pakai folder yang ada mati, program dimulai dengan folder pribadi yang baru. Setiap program login sendiri, di dalam pagar.

# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = Tidak ada yang dibagikan

# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = Hanya baca

# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = Lepas folder

# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = Hanya baca

# Tip of the button that shares a folder, and heading of its line.
# SAFETY: needs a human review before it ships
settings-ai-share-folder = Tambah folder

# Heading of the card listing folders shared with AI programs.
settings-ai-shared = Folder yang dibagikan

# Help text of the shared folders card (the information button).
settings-ai-shared-about = Folder lain di folder beranda tetap pribadi. Folder tersembunyi, dan folder yang menyimpan kunci, kata sandi, atau surel, tidak pernah dapat dibagikan. Folder yang dibagikan tersedia saat program dimulai berikutnya.

# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = Lepas komputer

# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local

# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = Tambah komputer

# Heading of the line for adding a computer.
settings-ai-add-computer = Tambah komputer

# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = Taruh kunci di setiap komputer: { $key }

# Tip of the button that makes a key for AI programs.
settings-ai-make-key = Buat kuncinya

# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = Buat kunci

# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = Komputer (ssh)

# Help text of the ssh card (the information button).
settings-ai-ssh-about = Di dalam pagar, ssh tersambung lewat Trindle, memakai kunci milik Trindle sendiri dan hanya untuk komputer yang tercantum. Program AI tidak pernah melihat kunci pribadi.

# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = Lepas kunci

# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = NAMA=nilai

# Tip of the button that gives AI programs a key.
settings-ai-give-key = Tambah kunci

# Heading of the line for adding a key.
settings-ai-add-key = Tambah kunci

# Heading of the card listing keys given to AI programs.
settings-ai-keys = Kunci

# Help text of the keys card (the information button).
settings-ai-keys-about = Program AI tidak pernah mendapat kunci dan token di sesi, hanya kunci yang ditambahkan ke daftar.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = Tidak ada program AI yang terpasang
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = Program tidak terpasang. Periksa namanya.

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Salinan Claude

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Menyimpan folder dan pengaturan Claude, serta folder proyek yang ditambahkan, dalam satu file bertanggal di folder cadangan Claude. Detail login tidak disertakan. Claude tidak boleh sedang berjalan. File yang akan diganti disimpan di samping yang baru.

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = Simpan salinan

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = Kembalikan salinan terbaru

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = Tambahkan folder proyek

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = Lepas

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = Pilih folder proyek

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = Bekerja

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = Tidak dapat menyelesaikan. Coba lagi.

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = Selesai. { $count } file tidak disertakan.

# Red words when Claude is running.
settings-ai-backup-running = Claude sedang berjalan. Tutup dulu lalu coba lagi.

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = Salinan lain sedang disimpan atau dikembalikan. Coba lagi nanti.

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = Tidak ada yang dapat disimpan atau dikembalikan

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = Salinan itu tidak dapat dipakai. Tidak ada yang diubah.

# Red words when there is too much to save.
settings-ai-backup-too-much = Terlalu banyak untuk disimpan. Hapus beberapa folder proyek, lalu coba lagi.

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = Tidak dapat menambahkan folder. Pilih folder lain.
