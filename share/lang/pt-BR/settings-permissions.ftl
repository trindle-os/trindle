
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Name of the Permissions page, in the page list and as its heading.
settings-permissions-title = Permissões

# Words people may search for to find the Permissions page, separated by spaces.
settings-permissions-keywords = permissões permitir privacidade flatpak flathub sandbox internet rede arquivos som microfone câmera bluetooth notificações plugins deb x11 xwayland programas antigos steam wine java tela terminal computador thunderbolt usb4 dock dispositivos

# Red words when a permission could not be changed and nothing more is known.
settings-permissions-not-changed = Não foi possível mudar a permissão. Tente de novo.

# Words beside a plugin when its change was saved but the plugin could not be started again.
settings-permissions-plugin-not-restarted = Salvo, mas o Trindle não conseguiu reiniciar o plugin. A mudança vale na próxima vez que ele iniciar.

# Said beside an app, plugin or switch once a permission change is saved.
settings-permissions-saved = Salvo
settings-permissions-version-and-note = { $version }. { $note }
settings-permissions-next-opening = Salvo. Vale a partir da próxima abertura.

# A permission's name and what is true with it off, one after another in a card's help text: { $title } is the permission, { $words } what it means.
settings-permissions-title-and-words = { $title }: { $words }

# Under the Allow older programs switch.
settings-permissions-older-why = Cada um roda separado. Se desligado, eles não abrem.

# SAFETY: needs a human review before it ships
# Heading of the card with the switch for older programs.
settings-permissions-older = Programas antigos

# Label and tip of the switch that lets older programs open.
settings-permissions-allow-older = Abrir programas antigos

# Help text on the Thunderbolt and USB4 card when the ports only carry screens.
settings-permissions-lets-in-screens = As portas são só para telas, então nenhum dispositivo alcança a memória do computador. Nada a perguntar.

# Help text on the Thunderbolt and USB4 card when the ports only carry USB and screens.
settings-permissions-lets-in-usb = As portas são só para USB e telas, então nenhum dispositivo alcança a memória do computador. Nada a perguntar.

# Help text on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-lets-in-all = As portas deixam todo dispositivo se conectar, então não há nada a perguntar. O firmware do computador decide.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry screens.
settings-permissions-short-screens = Só telas usam as portas.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry USB and screens.
settings-permissions-short-usb = Só USB e telas usam as portas.

# SAFETY: needs a human review before it ships
# Under Nothing to ask on the Thunderbolt and USB4 card, when the firmware lets every device in.
settings-permissions-short-firmware = O firmware deixa todo dispositivo se conectar.

# Under a package's name: its version number is { $v }.
settings-permissions-version = Versão { $v }

# Under a plugin's name when it asks for nothing: its version number is { $v }.
settings-permissions-version-asks-nothing = Versão { $v }. Não pede nada.

# Under a plugin's name, with no full stop, since more may follow: its version number is { $v }, and { $notes } lists what it may do that matters most, such as "it can act as you and it can type into your windows".
settings-permissions-version-notes = Versão { $v }: { $notes }

# Under a plugin's name: the words so far are { $sub }, then the ports it listens on in { $detail }.
settings-permissions-sub-listen = { $sub }. { $detail }

# Red words when a Thunderbolt or USB4 device could not be forgotten.
settings-permissions-not-forgotten = Não foi possível remover o dispositivo. Tente de novo.

# SAFETY: needs a human review before it ships
# Heading of the Thunderbolt and USB4 card.
settings-permissions-thunder = Thunderbolt e USB4

# Help text of the Thunderbolt and USB4 card: { $about } is a further sentence, or nothing.
settings-permissions-thunder-about = Dispositivos Thunderbolt e USB4 permitidos sempre se conectam sem perguntar. Remova um dispositivo para ser perguntado de novo. { $about }

# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-ports = Portas

# Under The ports while the Thunderbolt and USB4 card is read.
settings-permissions-reading-ports = Verificando as portas…

# Heading of a line on the Thunderbolt and USB4 card.
settings-permissions-devices-allowed = Dispositivos permitidos

# Under a line of the Thunderbolt and USB4 card while it is read.
settings-permissions-reading = Carregando…

# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-memory-apart = Proteção da memória

# Heading of the line on the Thunderbolt and USB4 card when the computer has no such ports.
settings-permissions-no-ports = Nenhuma porta Thunderbolt ou USB4

# Under Devices allowed when the computer has no Thunderbolt or USB4 ports.
settings-permissions-none-plug = Nenhum dispositivo se conecta assim.

# Heading of the line on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-nothing-ask = Nada a perguntar

# SAFETY: needs a human review before it ships
# Under Devices allowed when the ports let every device in themselves.
settings-permissions-every-one = Todos. As portas decidem.

# Help text of the Thunderbolt and USB4 card when the computer keeps devices away from memory.
settings-permissions-iommu = O computador também impede que os dispositivos acessem outra memória, então o risco é menor. Um dispositivo removido continua conectado até ser desconectado.

# Help text of the Thunderbolt and USB4 card when the computer does not keep devices away from memory.
settings-permissions-no-iommu = Um dispositivo removido continua conectado até ser desconectado. Ao conectá-lo de novo, a pergunta é feita de novo.

# Heading of the line on the Thunderbolt and USB4 card that lists the devices.
settings-permissions-asked-before = Consulta sobre novos dispositivos

# Red words when the list of allowed Thunderbolt devices could not be read: the reason is { $why }.
settings-permissions-devices-not-read = O Trindle não conseguiu ler a lista de dispositivos permitidos: { $why }

# Shown when no Thunderbolt or USB4 device has been allowed always.
settings-permissions-no-device = Nenhum dispositivo permitido ainda

# Tip of the button that forgets an allowed Thunderbolt or USB4 device.
settings-permissions-forget-device = Remover dispositivo

# Name given to a Thunderbolt or USB4 device that has none.
settings-permissions-a-device = Um dispositivo Thunderbolt

# SAFETY: needs a human review before it ships
# Under an allowed device's name when its maker is not known.
settings-permissions-may-always = Pode sempre se conectar

# SAFETY: needs a human review before it ships
# Under an allowed device's name: the maker is { $vendor }.
settings-permissions-made-by = Fabricado por { $vendor }. Pode sempre se conectar.

# Headline while the list of apps is being read.
settings-permissions-reading-apps = Verificando o que cada aplicativo pode usar…

# Headline while Flatpak is still answering: how many apps are listed.
settings-permissions-reading-each =
    { $n ->
        [one] Verificando o que { $n } aplicativo pode usar…
        [many] Verificando o que { $n } de aplicativos podem usar…
       *[other] Verificando o que { $n } aplicativos podem usar…
    }

# Headline when no app or plugin is kept in a box of its own.
settings-permissions-no-apps = Nenhum aplicativo ou plugin em caixa própria

# Headline when exactly one app is kept in a box of its own.
settings-permissions-one-app = Um aplicativo roda em caixa própria e só pode usar o que Permissões permite.

# Headline: how many apps and plugins are kept in a box of their own.
settings-permissions-many-apps =
    { $n ->
        [one] { $n } aplicativo ou plugin roda em caixa própria e só pode usar o que Permissões permite.
       *[other] { $n } aplicativos e plugins rodam cada um em caixa própria e só podem usar o que Permissões permite.
    }

# Heading of the card for apps from Flathub.
settings-permissions-flathub-apps = Aplicativos do Flathub

# Heading of the card for programs installed in their own folder.
settings-permissions-own-folder = Na própria pasta

# Heading of the card for plugins.
settings-permissions-plugins = Plugins

# Heading of the card for AppImages.
settings-permissions-appimages = AppImages

# Heading of the card for programs started from Folders.
settings-permissions-from-folders = Iniciados pelo Folders

settings-permissions-other = Outras configurações

# Under a kind of app on the Permissions page when none is installed.
settings-permissions-none-installed = Nenhum instalado

# Under a kind of app on the Permissions page when none has been run.
settings-permissions-none-run = Nenhum ainda

# Help text of the Plugins card (the information button).
settings-permissions-plugins-about = Plugins começam com limites, e só o que um plugin pede pode ser permitido. Um plugin em segundo plano reinicia na hora após uma mudança.

# Typing codes card: every short code Trindle swaps for words as words are typed.
# SAFETY: needs a human review before it ships
settings-permissions-codes = Códigos de digitação

settings-permissions-codes-about = Códigos curtos que o Trindle troca por palavras durante a digitação. Cada um mostra o plugin de onde vem.

settings-permissions-codes-none = Nenhum código ativo

# Button on a plugin's row: stops that plugin's codes.
# SAFETY: needs a human review before it ships
settings-permissions-codes-off = Desativar os códigos de { $name }

settings-permissions-codes-count =
    { $n ->
        [one] Um código, { $id }
       *[other] { $n } códigos, { $id }
        [many] { $n } códigos, { $id }
    }

# A code's second line: what it types and who owns it.
settings-permissions-code-types = Digita "{ $words }" para { $name }

settings-permissions-codes-more =
    { $n ->
        [one] Mais um código está ativo
       *[other] Mais { $n } códigos estão ativos
        [many] Mais { $n } códigos estão ativos
    }

# SAFETY: needs a human review before it ships
# Line on the typing codes card when the plugins folder could not be read: the list may be missing codes.
settings-permissions-codes-unread-line = Não foi possível ler a pasta de plugins

# SAFETY: needs a human review before it ships
# Red words under that line.
settings-permissions-codes-unread = O Trindle não conseguiu ler a pasta de plugins, então alguns códigos podem estar faltando.

settings-permissions-kind-tip = Tipo de aplicativo

# Heading of the card for programs that are not in a box.
settings-outside-heading = Fora de uma caixa

# Help text of that card (the information button): what Trindle can and cannot do for them.
settings-outside-about = O Trindle verifica a cada poucos segundos e informa o que encontra. Não pode impedir esses programas e pode deixar passar um que rode só por um instante. Programas em uma caixa só podem usar o que a caixa permite.

# Label of the switch for the notice about the network.
settings-outside-network = Avisar sobre uso da rede

# Label of the switch for the notice about the person's files.
settings-outside-files = Avisar sobre acesso a arquivos

# Tip of the round button that makes a program be said again; { $name } is the program.
settings-outside-forget = Remover { $name }

# Under a program marked fine for the network.
settings-outside-fine-network = Usar a rede não é informado.

# Under a program marked fine for the person's files.
settings-outside-fine-files = Ter arquivos abertos não é informado.

# The line in the card when no program is marked fine.
settings-outside-no-fine = Nenhum programa ignorado

# Heading of the card for downloaded files.
settings-downloads-heading = Arquivos baixados

# Help text of that card (the information button).
settings-downloads-about = Arquivos em Downloads, e arquivos que o navegador marcou como baixados, abrem em uma caixa. O programa que abre um deles recebe só esse arquivo, somente leitura, sem internet nem pastas. O botão Abrir do próprio navegador não está incluído, pois ele inicia o programa por conta própria.

# Label of the switch that opens downloaded files in a box.
settings-downloads-box = Abrir em uma caixa

# Tip of the switch that opens one type of downloaded file as normal; { $kind } is the type, such as pdf.
settings-downloads-normal = Abrir arquivos { $kind } normalmente

# Name of a file type in the list; { $kind } is the ending, such as pdf.
settings-downloads-type = Arquivos { $kind }

# The line in the card when no downloaded file has been opened in a box yet.
settings-downloads-none = Nenhum tipo de arquivo ainda

# Behind the i beside a box's folders switch (AppImages and programs started from Folders); "this" and "it" are that switch.
settings-permissions-files-off-about = Com esta opção desativada, o aplicativo recebe só o arquivo aberto com ele. Para salvar em qualquer outro lugar, ela precisa estar ativada.
