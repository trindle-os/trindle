# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Tip and name of the round button that closes or puts away a ring panel, a notice or a battery card.
ring-close = Fechar

# Tip and name of a button that opens what is shown (a notification's drive, a notification's program).
ring-open = Abrir

# Name of the line or button that opens Settings from the ring (plugin menus, the ring's own tools).
ring-settings = Configurações


# Line of a plugin's tray icon menu that shows its floating button again after it was closed.
ring-float-show = Mostrar botão

# Button of the small window a plugin's menu line opens to ask for words: runs the line with the words typed.
ring-float-ask-save = Salvar

# Button of the same window: shuts it and runs nothing.
# SAFETY: needs a human review before it ships
ring-float-ask-cancel = Cancelar

# First line of the ring's --help, printed in a terminal.
ring-cli-usage = Uso:

# Second line of the ring's --help, printed in a terminal: the command and where options go; the command's name is filled in.
ring-cli-command = { $program } [OPÇÃO…]

# Line of the ring's --help, printed in a terminal, above the list of options.
ring-cli-options = Opções:

# Help for the ring's --say option, printed in a terminal.
ring-cli-say = Executa um comando de voz a partir de texto, sem usar microfone

# Help for the ring's --background option, printed in a terminal.
ring-cli-background = Inicia fora de vista, para que o menu abra na hora na primeira vez

# Help for the ring's --show-desktop option, printed in a terminal.
ring-cli-show-desktop = Esconder todas as janelas para mostrar a área de trabalho, ou trazê-las de volta (Super+D)

# Help for the ring's --listen option, printed in a terminal.
ring-cli-listen = Abre o anel já ouvindo um comando de voz, como faz um atalho de teclado
# Help for the ring's --listen option, printed in a terminal.
# Shown instead of ring-cli-listen when the desktop has the bar.
ring-cli-listen-bar = Abre o menu da barra já ouvindo um comando de voz, como faz um atalho de teclado

# Help for the ring's --all option, printed in a terminal.
ring-cli-all = Abre o anel com todos os aplicativos mostrados ao redor
# Help for the ring's --all option, printed in a terminal.
# Shown instead of ring-cli-all when the desktop has the bar.
ring-cli-all-bar = Abre o menu da barra com todos os aplicativos mostrados

# Help for the ring's --power option, printed in a terminal.
ring-cli-power = Abre as opções de energia do anel: sair, reiniciar e desligar
# Help for the ring's --power option, printed in a terminal.
# Shown instead of ring-cli-power when the desktop has the bar.
ring-cli-power-bar = Abre as opções de energia da barra: sair, reiniciar e desligar

# Help for the ring's --favourites option, printed in a terminal.
ring-cli-favourites = Abre a página de favoritos nas Configurações

# Help for the ring's --restyle option, printed in a terminal.
ring-cli-restyle = Aplica na hora um novo visual das Configurações (claro ou escuro, ou uma nova cor de destaque)

# Help for the ring's --corners option, printed in a terminal.
ring-cli-corners = Configura de novo as áreas de toque nos cantos superiores

# Help for the ring's --notes option, printed in a terminal.
ring-cli-notes = Mover o controle do teclado para as notificações na tela (Super+N)

# Help for the ring's --float option, printed in a terminal.
ring-cli-float = Mover o controle do teclado para o botão flutuante de um plugin e depois para o próximo (Super+B)

# Error printed in a terminal when the ring is given an option it does not know.
ring-cli-unknown = opção desconhecida { $option }

# Error printed in a terminal when --say is given no words.
ring-cli-missing-say = falta um argumento para --say
# Error printed in a terminal when --say or --listen is run other than by a keyboard shortcut.
ring-cli-key-only = --say e --listen só funcionam a partir de um atalho de teclado

# Tip of the round button on an app's menu that removes the app.
# SAFETY: needs a human review before it ships
ring-uninstall = Desinstalar

# Line that replaces the uninstall button while the app is being removed.
# SAFETY: needs a human review before it ships
ring-uninstalling = Desinstalando

# Line that replaces the uninstall button once the app is removed.
# SAFETY: needs a human review before it ships
ring-uninstalled = Desinstalado

# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
ring-take-off = Remover do anel
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
# Shown instead of ring-take-off when the desktop has the bar.
ring-take-off-bar = Remover da barra

# Line that replaces that button while the app is being taken off the ring.
ring-taking-off = Removendo

# Line that replaces that button once the app is off the ring.
ring-taken-off = Removido

# Name of the ring's round button that opens Apps.
ring-tool-apps = Aplicativos

# Name of the ring's round button that opens Activity.
ring-tool-activity = Atividade

# Name of the ring's round button that opens Drives.
ring-tool-drives = Unidades

# Name of the ring's round button that takes a screenshot.
ring-tool-screenshot = Captura de tela

# Name of the ring's round button that opens the clipboard page.
ring-tool-clipboard = Área de transferência

# Name of the ring's round button that opens the notifications page.
ring-tool-notifications = Notificações

# Name of the ring's round button that starts the magnifier.
ring-tool-magnifier = Lupa

# Name of the ring's round button that picks a colour from the screen.
ring-tool-eye-dropper = Conta-gotas

# Name of the ring's round button that opens the report a problem window.
ring-tool-report = Relatar um problema ou enviar feedback

# Line in the ring when the item that was pressed is not there any more.
ring-gone = Isso não está mais lá.

# Line in the ring when nothing could open the item that was pressed.
ring-could-not-open = O Trindle não consegue abrir isso.

# Line in the ring while it listens to a spoken command.
ring-listening = Ouvindo… Diga um comando.

# Line in the ring while it works out what was said.
ring-working-out = Processando…

# Answer to the spoken command to close windows when none are open.
ring-nothing-to-close = Nada para fechar

# Answer to the spoken question what the time is: the time as 24 hour clock, then the weekday, day and month.
ring-voice-time = São { $time } de { $date }

# Answer to the spoken command to change brightness when the screen has no brightness control.
ring-brightness-fixed = O brilho não pode ser mudado pelo anel
# Answer to the spoken command to change brightness when the screen has no brightness control.
# Shown instead of ring-brightness-fixed when the desktop has the bar.
ring-brightness-fixed-bar = O brilho não pode ser mudado pela barra

# Answer to the spoken command for the on-screen keyboard when it is not installed.
ring-keyboard-missing = O teclado na tela não está instalado

# Screen reader name of the ring of open windows.
ring-open-windows = Janelas abertas

# Tip of the button on a window's menu that brings a minimised window back.
ring-window-restore = Restaurar

# Tip of the button on a window's menu that minimises it.
ring-window-minimise = Minimizar

# Tip of the button on a window's menu that brings a maximised window back to its size.
ring-window-restore-size = Restaurar tamanho

# Tip of the button on a window's menu that maximises it.
ring-window-maximise = Maximizar

# Tip of the button on a window's menu that moves the window to another desktop; { $n } is that desktop's number.
ring-window-move-desktop = Mover para a área de trabalho { $n }
# Tip of the marked button on a window's menu for the desktop the window is on; { $n } is its number.
ring-window-on-desktop = Na área de trabalho { $n }
# Tip of the ring's desktops button; { $n } is the desktop showing and { $count } how many there are.
ring-desktops = Área de trabalho { $n } de { $count }
# Tip of a button in the ring's card of desktops that goes to that desktop; { $n } is its number.
ring-desktop-go = Ir para a área de trabalho { $n }
# Tip of the button on a window's menu that stops a program that does not answer.
# SAFETY: needs a human review before it ships
ring-window-force-close = Forçar fechamento

# Name and screen reader name of the button in the ring that shows every app.
ring-all-apps = Todos os aplicativos
ring-bar-letters = Aplicativos pela primeira letra

# Name of the ring's round button that opens the power page.
ring-power = Energia

# Screen reader description of the ring's power button.
ring-power-spoken = Sair, reiniciar ou desligar

# Screen reader name of the ring's results while something is typed.
ring-finding = Procurando { $typed }

# Screen reader name of the time and date in the middle of the ring; pressing it opens Settings, Date and time.
ring-date-time = Data e hora

# Tip of the button on an app's menu that opens another window of an app already running.
ring-new-window = Nova janela

# Tip of the button on an app's menu that closes its windows.
ring-close-window =
    { $n ->
        [one] Fechar janela
        [many] Fechar todas as { $n } janelas
       *[other] Fechar todas as { $n } janelas
    }

# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
ring-star-unpin = Desafixar do anel
# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
# Shown instead of ring-star-unpin when the desktop has the bar.
ring-star-unpin-bar = Desafixar da barra

# Tip of the star on the menu of a favourite app: removes it from the favourites.
ring-star-remove = Remover dos favoritos

# Tip of the star on the menu of an app: adds it to the favourites.
ring-star-add = Adicionar aos favoritos

# Screen reader name of the red button that shows why an uninstall failed.
ring-not-done = Mostrar motivo

# Note on an app's menu when the middle of the ring has no room for another favourite; the number is how many it holds.
ring-middle-full = Máximo de { $n } favoritos atingido

# Choice on the ring's power page: lock the screen.
ring-power-lock = Bloquear

# Choice on the ring's power page: start the screensaver.
ring-power-screensaver = Protetor de tela

# Choice on the ring's power page: put the computer to sleep.
ring-power-suspend = Suspender

# Choice on the ring's power page: hibernate.
ring-power-hibernate = Hibernar

# Choice on the ring's power page: log out.
# SAFETY: needs a human review before it ships
ring-power-log-out = Sair

# Choice on the ring's power page: restart the computer.
# SAFETY: needs a human review before it ships
ring-power-restart = Reiniciar

# Choice on the ring's power page: turn the computer off.
# SAFETY: needs a human review before it ships
ring-power-shut-down = Desligar

# Line in the ring when a spoken or typed power choice needs a click to confirm.
ring-power-only-click = Clique para confirmar.

# Line in the ring when something other than the person tried to shut the computer down.
ring-power-only-own = Desligue com o mouse ou o teclado do próprio computador.

# Line in the ring when the power page closed because a program pressed a key.
ring-power-closed = A página de energia foi fechada porque um programa enviou o toque de uma tecla.

# Said in the middle of the ring when Close is chosen on a plugin's icon and none of its windows are open.
ring-plugin-not-open = Nada aberto para fechar

ring-startup-add = Iniciar ao entrar

ring-startup-remove = Parar de iniciar ao entrar

# Help for the option that opens the shortcut list, or closes it when it is showing.
ring-cli-shortcuts = Mostrar ou esconder a lista de atalhos de teclado (Super e K, a menos que mudado em Configurações)

# Tip on the app menu's red button when removing the app did not work.
ring-uninstall-failed = Não foi possível desinstalar.
# Shorter name of the Sound and video piece of All apps, for when the full name does not fit along it.
ring-category-media-short = Som
# Line in the ring when a spoken command, such as turning the sound down, did not work.
ring-voice-failed = Não foi possível executar esse comando.

# Said under the ring when sleep, log out, restart or shut down is pressed while Trindle is being installed.
ring-power-installing = O Trindle está sendo instalado. Espere até terminar.

# Help for the option that moves the keyboard onto the bar.
ring-cli-bar = Mover o controle do teclado para a barra, quando ela estiver em uso (Super+T)

# Screen reader name of the bar.
ring-bar = Barra

# Choice on the right click of a tool in the bar's tools list: take it out of the list.
ring-bar-hide = Ocultar

# Tip and screen reader name of the bar button with a spanner, which opens the list of tools; also the list's name.
ring-bar-tools = Ferramentas
# Choice on the right click of a hidden tool in the bar's tools list: list it again.
ring-bar-unhide = Reexibir
# Tip of the eye at the top of the bar's tools list, which shows the hidden tools too, greyed; and while they show.
ring-bar-eye-on = Mostrar ocultas
ring-bar-eye-off = Ocultar ocultas
# Said by the screen reader after the name of a hidden tool in the bar's tools list.
ring-bar-hidden-said = oculta

# Tip and screen reader name of the bar button with a star and a list, which opens the list of every favourite; also the list's name.
ring-bar-favourites = Favoritos
# Tip of the button at the head of a favourite's menu with the bar: keep it on the bar as an icon, or take it off (it stays a favourite).
ring-bar-keep = Manter na barra
ring-bar-take-off = Tirar da barra
# Said by the screen reader after the name of a favourite kept on the bar, in the favourites list.
ring-bar-kept-said = na barra
# Red line above the bar when a tool was hidden or put back but the choice could not be saved, so the strip is as it was.
ring-bar-tools-not-kept = Não salvo. A barra continua como estava.

# Choice on the menu of a tray icon the bar does not show: put it back on the bar.
ring-bar-add = Reexibir

# Said by the screen reader after a window's title on the bar, parted by commas: the window is in front, put away, or asking to be looked at.
ring-bar-window-front = na frente

ring-bar-window-minimised = minimizada

ring-bar-window-attention = pede atenção

# Tip of the button at the end of the bar's windows when they do not all fit; it opens the rest.
ring-bar-more-windows =
    { $count ->
        [one] Mais uma janela
       *[other] Mais { $count } janelas
    }

# Screen reader name of the clock on the bar: the time, then the date.
ring-bar-clock = { $time }, { $date }

# Screen reader name of the bar's menu of apps.
ring-bar-menu = Aplicativos

# Tip of the app menu button that starts the app on the second graphics card; shown only on a computer with two.
ring-other-gpu = Usar a outra placa de vídeo
ring-layout = Layout: { $name }
