# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = Instalar { $name }

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Boas-vindas

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Disco

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Privacidade

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Senha

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Conta

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Pronto

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Instalando

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Concluído

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Preparando

# Red line at the foot when the installer's helper could not be started.
installer-no-start = Não foi possível iniciar o instalador: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = Não foi possível ler o plano.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = Não foi possível ler o plano: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = A instalação parou. Nada mais foi gravado.

# Name of the round button at the foot that goes back a page.
installer-back = Voltar

# Name of the main button at the foot that goes to the next page.
installer-next = Avançar

# Name of the main button at the foot of the Ready page that starts the install.
installer-install = Instalar

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = Reiniciar agora

# Beside the keyboard test box on the first page.
installer-try-keyboard = Teste o teclado

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Digite para testar o teclado

# Note beside Install after one press, when the second press writes beside another system.
installer-arm = Clique de novo para instalar

# Note beside Install after one press, when the second press erases a whole disk.
# SAFETY: needs a human review before it ships
installer-arm-erase = Clique de novo para apagar e instalar

# Note beside Next on the first page while no language is chosen.
installer-missing-language = Escolha um idioma
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Escolha o idioma do Trindle

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Escolha um teclado

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Defina o fuso horário

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Escolha um disco

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Lendo as unidades de novo

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Digite a mesma senha do disco duas vezes

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Digite um nome de usuário

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Digite um nome para o computador

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Digite a senha duas vezes

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Escolha anel ou barra

installer-flatpak-no-browser = Nenhum navegador web será instalado

# Title of the first page.
installer-welcome-title = Boas-vindas ao { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Idioma
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Idioma do Trindle

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Teclado

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Horário

# Under a card's head while nothing has been chosen in its list.
installer-select = Selecione

# Title of the disk page.
installer-disks-title = Disco para o { $name }

# Sentence under the title of the disk page.
installer-disks-help = Substitui tudo no disco escolhido, a menos que se escolha instalar ao lado do que já está lá.

# Shown when the chosen disk is too small for the install.
installer-disks-none = O Trindle não encontrou um disco grande o bastante. Ele precisa de 20 GB.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = Apagar o disco inteiro

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Compartilhar o disco com { $what }

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } ficam para o que existe agora, e { $mine } são para o Trindle

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = Espaço vazio

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } e { $last }

# Under a disk's name: what is on it.
installer-disk-has = Contém { $list }

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = Contém { $list }, criptografado

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = Contém um sistema criptografado

# Under a disk's name: there is nothing on it.
installer-disk-empty = Vazio

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = Contém arquivos, mas nenhum sistema que o Trindle reconheça

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = Arquivo de swap, { $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = Criar arquivo de swap

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Instalar o Flatpak

# The two answers to that card's question.
installer-flatpak-yes = Sim
installer-flatpak-no = Não

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = O Secure Boot está ligado, então não é possível hibernar, mas um arquivo de swap ainda ajuda quando a memória acaba. Ele só é criado se o disco tiver bastante espaço.

# Title of the page about encrypting the disk.
installer-privacy-title = Criptografia do disco

# Head of the card with the three choices.
installer-privacy-locked = Bloqueio do disco

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = Não criptografar

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Criptografar, pedir senha ao iniciar

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Criptografar, desbloquear com chip TPM

# Head of the card about the TPM chip.
installer-privacy-about = Chip TPM

# In the card about the chip, on a computer that has one.
installer-privacy-chip = O computador tem um chip TPM. A primeira inicialização após a instalação pede a senha uma vez enquanto o chip é configurado. Depois disso, o chip desbloqueia o disco. Guarde a senha. Ela será necessária se o chip for trocado ou o disco for movido para outro computador.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = O computador não tem um chip TPM que o Trindle possa usar, então a senha é pedida a cada inicialização.

# Title of the disk password page.
installer-disk-title = Senha do disco

# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = Senha do disco

# Name of the round button that makes up a passphrase.
installer-disk-suggest = Sugerir frase secreta

# Label and name of the second box of a password, where it is typed again.
installer-same-again = Repetir senha

# Red line under the password boxes when the two do not match.
installer-mismatch = As duas senhas não correspondem.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = Cópia em papel

# Words in that card.
installer-disk-write-down-text = Anote a senha no papel e guarde-a em um lugar seguro, longe do computador. Sem ela, ninguém poderá abrir o disco. Não há como entrar de novo. Uma frase secreta de quatro palavras comuns é fácil de digitar e difícil de adivinhar.

# Title of the account page.
installer-you-title = Conta de usuário

# Head of the card with the name boxes.
installer-account = Nomes

# Label and name of the box for the person's name.
installer-your-name = Nome completo

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = João Silva
installer-user-name-example = joao
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = Nome de usuário

# Label and name of the box for the computer's name.
installer-host-name = Nome do computador

# Head of the card with the password boxes.
installer-your-password = Senha

# Label and name of the first password box.
installer-password = Senha

# Label of the strength meter and the name a screen reader gives it.
installer-strength = Força da senha

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Digite um nome de usuário.

# Red line under the account boxes: a name is too long.
installer-name-too-long = Esse nome é longo demais.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = Comece com uma letra a-z.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Use só a-z, 0-9, - e _.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = O sistema já usa esse nome.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Dê um nome ao computador.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Use só letras, números e -.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Adivinhada na hora.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] Adivinhada em cerca de { $n } minuto.
       *[other] Adivinhada em cerca de { $n } minutos.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] Adivinhada em cerca de { $n } hora.
       *[other] Adivinhada em cerca de { $n } horas.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] Adivinhada em cerca de { $n } dia.
       *[other] Adivinhada em cerca de { $n } dias.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] Levaria cerca de { $n } ano para adivinhar.
       *[other] Levaria cerca de { $n } anos para adivinhar.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = Levaria mais que toda a história registrada para adivinhar.

# Title of the Ready page.
installer-ready-title = Pronto para instalar

# Head of the card about security updates.
installer-ready-security = Atualizações de segurança

# In the card about security updates.
installer-ready-security-text = O { $name } instala as correções de segurança do Debian todo dia. Desative em Configurações, Sobre o computador.
installer-ready-notice = Software livre e de código aberto sob a GNU GPL versão 3, sem garantia.

# Sentence under the title when a whole disk will be replaced.
# SAFETY: needs a human review before it ships
installer-ready-replaced = Tudo em { $disk } será substituído.

# Sentence under the title when the install goes beside what is there.
installer-ready-kept = Tudo em { $part } é mantido, mas faça um backup antes. Uma queda de energia durante a redução pode causar perda de arquivos.

# Sentence under the title when no disk has been chosen.
installer-ready-none = Nenhum disco escolhido

# Name of a row in the list: the whole disk will be used.
# SAFETY: needs a human review before it ships
installer-ready-whole = Todo o { $disk }

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-whole-text = Tudo nele é substituído pelo { $name }.

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = Ao lado de { $part }

# Words of that row.
installer-ready-beside-text = { $part } é reduzida para { $size }, e o { $name } é instalado no espaço liberado.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = Nenhum disco

# Words of that row.
installer-ready-no-disk-text = Escolha um disco.

# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = Não criptografado

# Words of that row.
installer-ready-plain-text = Quem tirar o disco pode lê-lo.

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = Criptografado

# Words of that row when a password is typed at each start.
installer-ready-locked-password = A senha é digitada a cada inicialização.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = A senha é digitada uma vez, e depois o chip TPM desbloqueia o disco.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Mais um arquivo de swap de { $gb } GB.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Precisa de um chip TPM que o Trindle possa usar.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = O computador tem um chip TPM, que pode desbloquear um disco criptografado.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = O computador não tem um chip TPM que o Trindle possa usar.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle em { $trindle }, teclado { $keyboard }, horário { $zone }.

# Title of the page shown while the install runs.
installer-installing-title = Instalando o { $name }

# Head of the card that holds the short tour.
installer-tour = Um tour rápido

# Title of the last page.
installer-done-title = { $name } instalado

# Head of the card that repeats the warning about the disk password.
installer-done-keep = Senha do disco

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = O disco está criptografado. A primeira inicialização pede a senha do disco uma vez enquanto o chip é configurado, e depois o disco abre sozinho. Anote a senha no papel e guarde-a em um lugar seguro, longe do computador. Sem ela, ninguém poderá abrir o disco.

# In that card when the password is typed at each start.
installer-keep-password = O disco está criptografado. Se ainda não foi feito, anote a senha do disco no papel e guarde-a em um lugar seguro, longe do computador. Sem ela, ninguém poderá abrir o disco.

# Title of the first slide.
installer-slide-ring = Tudo em um círculo
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Tudo em um só menu

# Words of the first slide.
installer-slide-ring-text = Mova o ponteiro até a borda da tela e clique para abrir o anel. Os programas ficam ao redor, e a hora e os interruptores ficam no meio.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Clique no botão na ponta esquerda da barra, ou pressione a tecla Super, para abrir o menu. Os programas ficam no menu, com os controles deslizantes de som e brilho e os interruptores ao lado.

# Title of the second slide.
installer-slide-snapshots = Desfaça uma atualização com problema

# Words of the second slide.
installer-slide-snapshots-text = O Trindle faz um instantâneo do sistema antes e depois de cada mudança de software. Restaure o sistema para qualquer um deles em Configurações, ou pelo menu de inicialização se o computador não iniciar.

# Title of the third slide.
installer-slide-apps = Aplicativos que não atrapalham

# Words of the third slide.
installer-slide-apps-text = Aplicativos do Flathub, os próprios aplicativos do Debian, AppImages e fontes de software ficam todos em um só lugar, com backups que podem ser levados para outro computador.

# Title of the fourth slide.
installer-slide-yours = Personalize

# Words of the fourth slide.
installer-slide-yours-text = Escolha claro ou escuro, escolha sons e use uma área de transferência que lembra o que foi copiado.

# Title of the fifth slide.
installer-slide-small = Pequeno e silencioso

# Words of the fifth slide.
installer-slide-small-text = A área de trabalho usa pouca memória e inicia em poucos segundos, então um laptop mais antigo parece novo de novo.

# Title of the tour slide about the ring.
installer-tour-ring = O anel é toda a área de trabalho

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Clique na borda da tela e o anel abre

# Note on the ring picture, at the time.
installer-tour-ring-time = A hora e a data ficam no meio

# Note on the ring picture, at the programs.
installer-tour-ring-programs = Os programas ficam ao redor

# Note on the ring picture, at the switches.
installer-tour-ring-switches = Interruptores para som, tela, todos os aplicativos, manter ativo e desligar

# Title of the tour slide about Settings.
installer-tour-settings = Configurações, em palavras simples

# Note on the Settings picture, at Network.
installer-tour-settings-network = Entre em uma rede Wi-Fi em Rede

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Claro ou escuro, quando quiser

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Vinte cores, ou digite outra

# Title of the tour slide about Apps.
installer-tour-apps = Aplicativos, para todo o resto

# Note on the Apps picture, at the list.
installer-tour-apps-many = Milhares de programas gratuitos, do Flathub e do Debian

# Note on the Apps picture, at updates.
installer-tour-apps-updates = Atualizações para tudo, inclusive o próprio Trindle

# Title of the tour slide about voice control.
installer-tour-voice = Fale com o computador

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = O controle por voz fica em Configurações, depois Anel
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = O controle por voz fica em Configurações, depois Barra

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Pressione Adicionar controle por voz uma vez. O download tem cerca de 150 MB e leva alguns minutos

# Note on the voice picture, about what to say.
installer-tour-voice-say = Depois toque no meio do anel e diga o nome de um aplicativo, “mais alto” ou “configurações de Wi-Fi”
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Depois mantenha pressionado o botão de menu e diga o nome de um aplicativo, “mais alto” ou “configurações de Wi-Fi”

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = A fala é entendida no computador e nunca é enviada para outro lugar

# Title of the tour slide about snapshots.
installer-tour-snapshots = Volte a antes de uma mudança

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = O Trindle faz um instantâneo antes de cada atualização

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = Se algo quebrar, volte pelo menu de inicialização

# Name of the picture of the ring, and the head of its card.
installer-live-caption = O anel, com tudo dentro dele
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = A barra, com o menu dela

# Head of the card with the three first things to do.
installer-live-begin = Primeiros passos

# Name of the first thing to do.
installer-live-open = Abra o anel
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Abra o menu

# Name of the second thing to do.
installer-live-speak = Usar controle por voz

# Name of the third thing to do.
installer-live-tab = Tudo no anel
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = Tudo no menu

# The choice of the dark look.
installer-live-dark = Escuro

# The choice of the light look.
installer-live-light = Claro

# Name the screen reader gives to the choice between dark and light.
installer-live-look = Claro ou escuro

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = Dar uma olhada primeiro

# Name of the main button that opens the installer.
installer-live-install = Instalar o { $name }

# Foot of the install page while room is made on the disk.
installer-step-room = Particionando o disco

# Foot of the install page while the disk is prepared.
installer-step-prepare = Preparando o disco

# Foot of the install page while a place is made beside another system.
installer-step-place = Criando partições para o Trindle

# Foot of the install page while the disk is looked at.
installer-step-check = Verificando o que já está no disco

# Foot of the install page while another system is made smaller.
installer-step-smaller = Reduzindo o outro sistema

# Foot of the install page while the disk is encrypted.
installer-step-lock = Criptografando disco

# Foot of the install page while the TPM chip is set up.
installer-step-chip = Configurando o chip TPM

# Foot of the install page while the system is copied.
installer-step-copy = Copiando o Trindle para o disco

# Foot of the install page while settings are written.
installer-step-settings = Gravando as configurações

# Foot of the install page while the person's account is made.
installer-step-account = Criando a conta

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Removendo arquivos necessários só para o pen drive

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Adicionando o Flatpak

# Foot of the install page while the start-up files are made.
installer-step-startup = Criando os arquivos de inicialização

# Foot of the install page while the boot menu is set up.
installer-step-boot = Configurando o menu de inicialização

# Foot of the install page while snapshots are set up.
installer-step-snapshots = Configurando os instantâneos

# Foot of the install page at the very end.
installer-step-finishing = Finalizando

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = O { $program } não conseguiu iniciar: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = O { $program } não terminou. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = Não foi possível gravar { $path }: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } não é um disco.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } não é um disco.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = Nenhum disco foi escolhido.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = O Trindle não pode usar esse nome de usuário.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = O Trindle não pode usar esse nome de computador.

# Red line at the foot: the language cannot be used.
installer-bad-language = O Trindle não pode usar esse idioma.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = O Trindle não pode usar esse teclado.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = O Trindle não pode usar esse fuso horário.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = Esse nome tem um caractere que o Trindle não pode usar.

# Red line at the foot: a password has a line break in it.
installer-bad-password = Uma senha não pode ter quebra de linha.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = A segunda parte do instalador precisa ser executada como root.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = O disco não tem uma partição de inicialização para compartilhar, então o Trindle não pode ser instalado ao lado do que já existe nele.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = O Trindle não encontrou a nova partição.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = Não foi possível ler o tamanho de { $part }.

# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = O Trindle não consegue reduzir partições { $fs }.

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = O Trindle não consegue reduzir uma partição de tipo desconhecido.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = É necessária uma senha para criptografar o disco.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = Uma senha de 4 a 12 dígitos seria lida como o PIN.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = Não foi possível copiar o sistema: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = Não foi possível copiar o sistema. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = Não há espaço suficiente para um arquivo de swap.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = O espaço é pequeno demais para um arquivo de swap.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = O Trindle não conseguiu ler onde o arquivo de swap está no disco.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = O Trindle não conseguiu identificar as novas partições.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = Não foi possível definir o fuso horário: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = O Trindle não conseguiu instalar o menu de inicialização.

# Name of that button after one press, when a second press goes ahead.
installer-sure = Confirmar instalação

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = Veja o que está aberto, use a área de transferência e mostre a área de trabalho com um botão

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } é o pendrive de onde o Trindle está rodando.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } está em uso. Feche o que o estiver usando e escolha o disco de novo.

# Said beside how far the install has got, once it has started.
installer-started = Instalando

# The button that ends an install under way.
installer-halt = Parar

# Beside Stop after its first press.
installer-halt-sure = Parar a instalação? O conteúdo antigo do disco já foi apagado.

# While an install is being stopped.
installer-halting = Parando

# When Stop could not let go of the disk.
installer-halt-stuck = O Trindle não conseguiu liberar o disco. Reinicie o computador para tentar de novo.

# The copy is done and the person is still answering.
installer-step-waiting = Copiado. Aguardando respostas.

installer-already-running = Outro instalador já está em execução.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = O Trindle precisa de pelo menos 1 GB de memória, e o computador tem menos.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = A criptografia do disco precisa de inicialização UEFI, que o computador não usa.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = O Windows em { $part } foi hibernado ou desligado com a inicialização rápida. Reduzir o tamanho agora pode fazer o Windows perder arquivos. Inicie o Windows, escolha Reiniciar e tente de novo.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = O Trindle está instalado, mas não conseguiu configurar os instantâneos: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = O Trindle está instalado, mas não conseguiu adicionar os instantâneos ao menu de inicialização: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = Nem tudo foi configurado

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = O Trindle não conseguiu criar uma frase secreta. Digite uma.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } não é o disco que foi mostrado. Escolha o disco de novo.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = O firmware é de 32 bits, então o Trindle precisa do disco inteiro.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } não usa uma tabela de partições GPT, então o Trindle não pode ser instalado ao lado do que já existe nele.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = A partição de inicialização do disco é pequena demais para ser compartilhada, então o Trindle não pode ser instalado ao lado do que já existe nele.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = O Trindle foi instalado, mas não conseguiu criar o arquivo de swap: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = O Trindle não conseguiu identificar { $dev } depois de configurá-lo.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = Tudo em { $disk } será substituído ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } parou antes de terminar: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = Não foi possível configurar o chip TPM, então o disco pede a senha toda vez que o computador inicia.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = O Trindle foi instalado, mas a tela da senha do disco pode usar um teclado americano.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = O Trindle foi instalado, mas não conseguiu ativar a tela de login: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = O Trindle foi instalado, mas não foi possível adicionar o Flatpak: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = O Flatpak foi adicionado, mas as partes dele permanecerão quando for desativado: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = O Trindle foi instalado, mas ainda não vai receber as próprias atualizações: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = O Trindle foi instalado, mas os instantâneos diários da pasta pessoal estão desativados. Ative-os em Configurações, Instantâneos.

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = O Trindle foi instalado, mas não conseguiu se adicionar à lista de inicialização do computador: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = Não foi possível remover do novo sistema a conta { $user } usada pelo pendrive.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Menor que a memória do computador, então ele não pode hibernar.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB, o suficiente para hibernar

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = Tamanho do arquivo de swap

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = O Trindle está sendo instalado

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = O Trindle não encontrou nenhum disco que possa usar. Ele precisa de 20 GB. Alguns notebooks escondem o disco: defina o modo de armazenamento da BIOS como AHCI. Se o Windows estiver nele, configure o Windows para AHCI primeiro, ou ele não vai iniciar.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = não foi possível ler os pacotes do Flatpak no pendrive

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = O Trindle foi instalado, mas a cópia do Flatpak do pendrive ainda está no disco: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Criptografar, desbloquear com chip TPM e PIN

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = O computador tem um chip TPM. A primeira inicialização após a instalação pede a senha uma vez enquanto o chip é configurado. Depois disso, o chip desbloqueia o disco quando o PIN é digitado, e se bloqueia sozinho após alguns PINs incorretos. Guarde a senha. Ela será necessária se o PIN for esquecido, o chip for trocado ou o disco for movido para outro computador.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = Repita o PIN

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = O PIN deve ter de 6 a 12 dígitos.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = Os dois PINs não são iguais.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Digite o mesmo PIN duas vezes

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = É preciso um PIN de 6 a 12 dígitos para o chip.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = A senha é digitada uma vez, e depois o chip TPM desbloqueia o disco com o PIN.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = O disco está criptografado. A primeira inicialização pede a senha do disco uma vez enquanto o chip é configurado, e depois o chip desbloqueia o disco com o PIN. Anote a senha no papel e guarde-a em um lugar seguro, longe do computador. Sem ela, ninguém poderá abrir o disco.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Com Flatpak.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Sem Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle beta
# Line under the beta heading.
installer-beta-line = Seu feedback é muito bem-vindo.
# Button in the beta note that opens the report window.
installer-beta-send = Relatar um problema ou enviar feedback
installer-privacy-chip-bios = Precisa de inicialização UEFI.
installer-privacy-chip-32 = Precisa de inicialização UEFI de 64 bits.
installer-chip-needs-64 = O chip TPM precisa de inicialização UEFI de 64 bits, que o computador não tem.
