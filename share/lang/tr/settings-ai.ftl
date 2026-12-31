# machine translated (Turkish), not yet reviewed by a person.

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = Yapay zekâ programları

# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = yapay zekâ ai programlar claude codex cursor gemini aider ajan çit koruma alanı sandbox özel klasörler paylaş ssh anahtarlar belirteç token sudo

# Headline of the AI programs page.
settings-ai-note = Koruma alanı, yapay zekâ programlarını kişisel dosyalardan uzak tutar. Örneğin kandırılmış bir programın banka dökümlerini toplayıp dışarı göndermesini engeller. Koruma sınırlıdır ve garanti değildir. Bir program kararlıysa, bilgisayarın yazılımında bir açık varsa ya da bir istek onaylanır veya bir klasör paylaşılırsa yine de bir şey sızabilir.

# Red words when a change to the fence could not be made.
settings-ai-not-changed = Ayar değiştirilemedi. Yeniden deneyin.

# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = Kaydedildi

# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = Paylaşılacak bir klasör seçin

# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = Anahtar oluşturulamadı. Yeniden deneyin.

# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = Yalnızca listelenen siteler

# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = Siteyi kaldır

# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com

# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = Site ekle

# Heading of the line for adding a site.
settings-ai-add-site = Site ekle

# Heading of the card that limits the network of AI programs.
settings-ai-network = Ağ

# Help text of the Network card (the information button).
settings-ai-network-about = Kapalıyken yapay zekâ programları ağı normal şekilde kullanır. Açıkken yalnızca aşağıdaki sitelere https üzerinden ulaşır ve koruma alanının kendi ağı olmaz. Bir programın araçları kendilerine verilen vekil sunucu ayarlarını kullanmalıdır. Yapay zekâ hizmetinin sitesini ve kurulumun gerek duyduğu paket kaynaklarını ekleyin.

# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = Koruma alanında tut

# Under the fence switch when it is off.
settings-ai-fence-off = Koruma alanı kapalı. Yapay zekâ programları artık kullanıcının görebildiği her şeyi görebilir.

# Heading of the card with the fence switch.
settings-ai-the-fence = Koruma alanı

# Help text of The fence card (the information button).
settings-ai-fence-about = Yapay zekâ programları sistemi yine kullanabilir. Ana klasör yerine, çalıştırmalar arasında korunan boş, özel bir klasör alırlar. İçinde yalnızca paylaşılan klasörler görünür. Diğer programları, oturumu, anahtarları ya da parolaları göremezler. Listedeki bir adla değil de başka bir yolla başlatılan bir program koruma alanına alınmaz.

# SAFETY: needs a human review before it ships
# Label of the switch that fences one AI program: its name is { $name }.
settings-ai-fence-name = { $name } programını koruma alanına al

# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = { $name } programını kaldır

# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = { $name } için mevcut klasörü kullan

# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = Mevcut klasörü kullan

# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude

# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = Program ekle

# Help text of the AI programs card (the information button).
settings-ai-programs-about = Programlar koruma alanının içinde başlar. Mevcut klasörü kullan kapalıysa program yepyeni bir özel klasörle başlar. Her program koruma alanının içinde kendi oturumunu açar.

# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = Hiçbir şey paylaşılmıyor

# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = Salt okunur

# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = Klasörü kaldır

# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = Salt okunur

# SAFETY: needs a human review before it ships
# Tip of the button that shares a folder, and heading of its line.
settings-ai-share-folder = Klasör ekle

# Heading of the card listing folders shared with AI programs.
settings-ai-shared = Paylaşılan klasörler

# Help text of the shared folders card (the information button).
settings-ai-shared-about = Ana klasördeki diğer klasörler özel kalır. Gizli klasörler ve anahtar, parola ya da posta tutan klasörler hiçbir zaman paylaşılamaz. Paylaşılan bir klasör, program bir sonraki başlayışında kullanılabilir olur.

# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = Bilgisayarı kaldır

# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local

# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = Bilgisayar ekle

# Heading of the line for adding a computer.
settings-ai-add-computer = Bilgisayar ekle

# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = Anahtarı her bilgisayara koyun: { $key }

# SAFETY: needs a human review before it ships
# Tip of the button that makes a key for AI programs.
settings-ai-make-key = Anahtarı oluştur

# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = Anahtar oluştur

# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = Bilgisayarlar (ssh)

# Help text of the ssh card (the information button).
settings-ai-ssh-about = Koruma alanının içinde ssh, kendi anahtarını kullanarak ve yalnızca listelenen bilgisayarlar için Trindle üzerinden bağlanır. Yapay zekâ programları kişisel anahtarları asla görmez.

# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = Anahtarı kaldır

# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = AD=değer

# Tip of the button that gives AI programs a key.
settings-ai-give-key = Anahtar ekle

# SAFETY: needs a human review before it ships
# Heading of the line for adding a key.
settings-ai-add-key = Anahtar ekle

# Heading of the card listing keys given to AI programs.
settings-ai-keys = Anahtarlar

# Help text of the keys card (the information button).
settings-ai-keys-about = Yapay zekâ programları oturumdaki anahtarları ve belirteçleri asla almaz, yalnızca listeye eklenen anahtarları alır.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = Kurulu yapay zekâ programı yok
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = Program kurulu değil. Adı denetleyin.

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Claude kopyası

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Claude'un klasörlerini ve ayarlarını, eklenen proje klasörleriyle birlikte, Claude yedekleri klasöründe tarihli tek bir dosyaya kaydeder. Giriş bilgileri dahil edilmez. Claude çalışmıyor olmalı. Değiştireceği dosyalar yenilerinin yanında saklanır.

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = Kopya kaydet

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = En yeni kopyayı geri yükle

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = Proje klasörü ekle

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = Kaldır

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = Proje klasörü seçin

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = Çalışıyor

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = Tamamlanamadı. Yeniden deneyin.

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = Bitti. { $count } dosya dahil edilmedi.

# Red words when Claude is running.
settings-ai-backup-running = Claude çalışıyor. Kapatıp yeniden deneyin.

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = Başka bir kopya kaydediliyor ya da geri yükleniyor. Daha sonra yeniden deneyin.

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = Kaydedilecek ya da geri yüklenecek bir şey yok

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = Bu kopya kullanılamaz. Hiçbir şey değiştirilmedi.

# Red words when there is too much to save.
settings-ai-backup-too-much = Kaydedilecek çok fazla şey var. Bazı proje klasörlerini kaldırıp yeniden deneyin.

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = Klasör eklenemedi. Başka birini seçin.
