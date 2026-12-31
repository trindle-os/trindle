
# machine translated (Indonesian), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = Tidak ada yang meninjau proyek ini. Setiap unduhan dicocokkan dengan checksum dari GitHub jika ada; tanda tangan tidak diperiksa.

# What a project with nothing to install here is told as.
store-gh-no-files = Rilis proyek tidak punya file AppImage, Flatpak, atau .deb untuk komputer.

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub tidak punya rilis untuk proyek.

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = Mencari kunci di gantungan kunci

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = Sebuah kunci tersimpan

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = Tidak ada kunci tersimpan

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = Tidak ada gantungan kunci, jadi kunci tidak dapat disimpan

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = Kunci GitHub masih ada di file biasa lama, yang tidak lagi dibaca Trindle. { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } Jadi Trindle memakai GitHub tanpa kunci, meskipun ada kunci yang tersimpan.

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle tidak dapat mengirim kunci GitHub yang tersimpan karena ada spasi atau pindah baris di dalamnya, jadi GitHub dipakai tanpa kunci. Hapus kunci itu dan tempel lagi.

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = File tidak bisa dihapus.

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = Gantungan kunci tidak menyimpannya, jadi Trindle memakai GitHub tanpa kunci.

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = Kunci adalah satu baris tanpa spasi. Kunci yang ditempel punya pindah baris atau spasi. Tempel kuncinya saja.

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub berhenti menjawab untuk sementara, karena { $which }. { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub berhenti menjawab untuk sementara, karena { $which }. { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = Coba lagi nanti.

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
       *[other] Seharusnya menjawab lagi dalam sekitar { $n } menit.
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = GitHub mengizinkan 30 pencarian per menit

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = GitHub mengizinkan 10 pencarian per menit

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = 5.000 permintaan per jam yang diizinkan kunci sudah habis dipakai

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = GitHub mengizinkan 60 permintaan per jam dari satu alamat tanpa kunci

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = Kunci GitHub menaikkannya menjadi 5.000. Tekan tombol kunci di kanan atas Cari di GitHub.

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub tidak menerima kunci itu. Buat yang baru, atau hapus yang lama, dengan tombol kunci di kanan atas Cari di GitHub.

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub mengembalikan { $code }.

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub memblokir permintaan, meskipun batasnya belum tercapai.

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub memblokir permintaan: { $why }.

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
       *[other] Trindle tidak dapat melihat { $n } proyek yang ditemukannya, jadi tidak ditampilkan
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }.

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }.

# Red words when GitHub could not be reached.
store-gh-unreached = GitHub tidak bisa dijangkau.

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = Proyek yang menyebut AppImage tidak dicari, karena GitHub tidak menjawab. { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = Mengunduh

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = Memasang

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = Unduhan tidak selesai. { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = Unduhan tidak cocok dengan checksum dari GitHub, jadi tidak dipasang.
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = Alamat tidak dimulai dengan https.

# The size of a download that is under a megabyte.
store-size-under = di bawah 1 MB
