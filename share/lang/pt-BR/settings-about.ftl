# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Name of the About page in the Settings side bar and its title.
settings-about-title = Sobre o computador

# Words the Settings search matches the About page by, in lower case.
settings-about-keywords = nome do host nome do computador nome da rede sobre sistema versão debian trindle memória ram processador cpu disco gráficos tela modelo kernel atividade programas em execução ocupado gerenciador de tarefas monitor do sistema discos unidades usb espaço

# What is shown when a fact about the computer cannot be found.
settings-about-unknown = Desconhecido

# The processor line; model is its name and cores how many threads it runs at once.
settings-about-processor =
    { $cores ->
        [one] { $model }, { $cores } thread
        [many] { $model }, { $cores } threads
       *[other] { $model }, { $cores } threads
    }

# The graphics line for an Intel graphics chip.
settings-about-gpu-intel = Gráficos Intel

# The graphics line for an AMD graphics chip.
settings-about-gpu-amd = Gráficos AMD

# The graphics line for an NVIDIA graphics chip.
settings-about-gpu-nvidia = Gráficos NVIDIA

# The graphics line inside a virtual machine.
settings-about-gpu-virtual = Gráficos de máquina virtual

# The graphics line for a graphics chip of a kind Trindle does not name.
settings-about-gpu-other = Outra placa de vídeo

# One screen in use: its size in pixels and how many times a second it redraws.
settings-about-screen = { $width } × { $height } a { $hz } Hz

# Figure on the memory tile: how much memory is in use now; amount is like 5.0 GB.
settings-about-in-use = { $amount } em uso

# Figure on the disk tile: how much disk is free; amount is like 290 GB.
settings-about-free = { $amount } livres

# Words under the figure on the memory and disk tiles: the whole size; amount is like 16 GB.
settings-about-of = de { $amount }

# The sentence at the top of About; version is Trindle's version and on is how long the computer has been on, like "3 hours".
settings-about-said = Trindle { $version }. Ligado há { $on }.

# The same sentence at the top of About when the disk is nearly full.
settings-about-said-full = Trindle { $version }. Ligado há { $on }. O disco está quase cheio.

# How long a start took, under a minute, in the list of starts; n is like 9.8.
settings-about-boot-seconds = { $n } segundos

# How long a start took, a minute or more, in the list of starts; n is like 1:05.2.
settings-about-boot-minutes = { $n } minutos

# How long the computer has been switched on, under an hour.
settings-about-up-minutes =
    { $n ->
        [one] { $n } minuto
        [many] { $n } minutos
       *[other] { $n } minutos
    }

# How long the computer has been switched on, under two days.
settings-about-up-hours =
    { $n ->
        [one] { $n } hora
        [many] { $n } horas
       *[other] { $n } horas
    }

# How long the computer has been switched on, two days or more.
settings-about-up-days =
    { $n ->
        [one] { $n } dia
        [many] { $n } dias
       *[other] { $n } dias
    }

# Red words under the computer name box when the name is not allowed.
settings-about-name-bad = Use só letras, números e hifens. Não comece nem termine com hífen.

# Words under the computer name box while the password window is open.
settings-about-name-waiting = Aguardando a senha…

# Red words under the computer name box when renaming failed.
settings-about-name-failed = Não foi possível renomear o computador.

# Words under the computer name box after renaming worked.
settings-about-name-done = Os programas abertos usam o novo nome após o próximo login.

# Placeholder and spoken name of the typing box for the computer's name.
settings-about-name-entry = Nome do computador

# Tip of the save button beside the computer name box.
settings-about-rename = Renomear computador

# Bold line of the computer name setting.
settings-about-name = Nome do computador

# Heading of the card with the computer's name.
settings-about-name-group = Nome

# Heading of the card about the computer's hardware.
settings-about-hardware = Computador

# Heading of the card about the software.
settings-about-software = Software

# Bold line naming Trindle's compositor.
settings-about-sw-compositor = Compositor próprio do Trindle

# Bold line saying how many apps are installed; n is the count.
settings-about-sw-apps =
    { $n ->
        [one] { $n } aplicativo
        [many] { $n } aplicativos
       *[other] { $n } aplicativos
    }

# Heading of the card with the ways to Activity and Drives.
settings-about-more = Mais detalhes

# Bold line of the setting that opens Activity.
settings-about-activity = Programas em execução

# Tip of the arrow that opens the Activity program.
settings-about-activity-name = Atividade

# Bold line of the setting that opens Drives.
settings-about-drives = Unidades e espaço

# Tip of the arrow that opens the Drives program.
settings-about-drives-name = Unidades

# Red words under the start-up times line when the file could not be saved.
settings-about-times-failed = O Trindle não conseguiu salvar os tempos de inicialização em Downloads.

# First line of the saved start-up times file: the two columns, separated by a comma.
settings-about-times-heading = Data e hora,Segundos

# File name of the saved start-up times, in Downloads.
settings-about-times-file = Tempos de inicialização do Trindle.csv

# Words under the start-up times line after the file was saved; file is the file's name.
settings-about-times-saved = Em Downloads, como { $file }

# Label of the word button that saves every start-up time.
settings-about-times-save = Salvar

# Spoken name of the Save button for the start-up times.
settings-about-times-save-spoken = Salvar todos os tempos de inicialização em Downloads

# Bold line of the setting that saves the start-up times.
settings-about-times-keep = Salvar o tempo de cada inicialização

# Heading of the card with the last ten start-up times.
settings-about-times = Últimas dez inicializações

# Heading of the memory tile.
settings-about-memory = Memória

# Heading of the disk tile.
settings-about-disk = Disco

# Heading of the card on About that holds the switch and the optional names for problem reports.
settings-about-reports = Relatórios de problemas

# Switch: whether Trindle asks about problems and about sharing reports. Name of the switch for the screen reader too.
settings-about-reports-offer = Oferecer envio de relatórios

# Box for the optional Buildmorphic username, also its name for the screen reader. Buildmorphic is a name.
settings-about-reports-name = Nome de usuário do Buildmorphic

# Box for the optional GitHub name, also its name for the screen reader. GitHub is a name.
settings-about-reports-github = Nome no GitHub

# Name of the round button that opens the Buildmorphic community website, and of its line.
settings-about-reports-community = Comunidade

# Said under the switch when it is turned off and reports that were waiting to be sent were deleted; n is how many.
settings-about-reports-deleted =
    { $n ->
        [one] Desligado. { $n } relatório em espera foi apagado.
       *[other] Desligado. { $n } relatórios em espera foram apagados.
    }

# Said in red under the switch when it is turned off but some waiting reports could not be deleted; n is how many.
settings-about-reports-kept =
    { $n ->
        [one] Desligado, mas { $n } relatório em espera não pôde ser apagado.
       *[other] Desligado, mas { $n } relatórios em espera não puderam ser apagados.
    }

# Heading of the card with the switch for looking for updates.
settings-about-updates = Atualizações

# Bold line of the switch for looking for updates by itself; also the switch's name for a screen reader.
settings-about-updates-by-itself = Verificar atualizações

# Words under the Check for updates switch while the password window is open.
settings-about-updates-waiting = Aguardando a senha…

# Bold line of the switch for Debian's security fixes; also the switch's name for a screen reader.
settings-about-security = Atualizações de segurança

# Warning line under the Security updates switch when it is off.
settings-about-security-off = As correções de segurança não se instalam mais sozinhas.

# Said in red under the switch when it is turned off but the Reporting add-on could not delete the reports it keeps; the reason follows.
settings-about-reports-addon-kept = Desligado, mas os relatórios em espera do complemento Reporting não foram apagados.
