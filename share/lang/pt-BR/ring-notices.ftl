
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Title of the low battery warning card, and the line under Charging when the charger goes in.
ring-battery-at = Bateria em { $pct }%

# Line under the low battery warning's title.
ring-battery-plug-in = Conecte o carregador em breve.

# Title of the card that shows for a few seconds when the charger goes in.
ring-battery-charging = Carregando

# Title of the card that shows for a few seconds when the charger comes out.
ring-battery-unplugged = Carregador desconectado

# Line under the title when the charger comes out.
ring-battery-running = Usando a bateria, em { $pct }%

# Choice on the snooze page of a notification circle (how long to put it off).
ring-snooze-10-minutes = 10 minutos

# Choice on the snooze page of a notification circle.
ring-snooze-1-hour = 1 hora

# Choice on the snooze page of a notification circle.
ring-snooze-6-hours = 6 horas

# Choice on the snooze page of a notification circle.
ring-snooze-next-morning = Amanhã de manhã

# Tip and screen reader name of the snooze choice for ten minutes.
ring-snooze-for-10-minutes = Adiar por 10 minutos

# Tip and screen reader name of the snooze choice for an hour.
ring-snooze-for-1-hour = Adiar por 1 hora

# Tip and screen reader name of the snooze choice for six hours.
ring-snooze-for-6-hours = Adiar por 6 horas

# Tip and screen reader name of the snooze choice for the next morning.
ring-snooze-for-next-morning = Adiar para amanhã de manhã

# Tip of the button on the snooze page that goes back to the notification's message.
ring-act-back = Voltar à mensagem

# Tip of the pin button when the notification is already pinned.
ring-act-unpin = Desafixar

# Tip of the pin button on a notification circle: keeps it until closed.
ring-act-pin = Fixar

# Tip of the button on a notification circle that opens the snooze choices.
ring-act-snooze = Adiar

# SAFETY: needs a human review before it ships
# Tip of the button on the stack of notification circles that clears them all.
ring-act-clear-all = Remover tudo

# Tip of the copy button for a moment after the message was copied.
ring-act-copied = Copiado

# Tip of the button on a notification circle that copies its message.
ring-act-copy = Copiar mensagem

# Line under the title of the notice that says one of Trindle's programs crashed.
ring-crash-click = Clique para copiar os detalhes para um assistente.

# Name of Trindle's own main program in the crash notice.
ring-crash-trindle = Trindle

# Name of the desktop part in the crash notice.
ring-crash-desktop = A área de trabalho do Trindle

# Name of the login screen in the crash notice.
ring-crash-greeter = A tela de login do Trindle

# Name of the lock screen in the crash notice.
ring-crash-lock = A tela de bloqueio do Trindle

# Name of Settings in the crash notice.
ring-crash-settings = As Configurações do Trindle

# Name of Apps in the crash notice.
ring-crash-apps = Os Aplicativos do Trindle

# Name of any other Trindle program in the crash notice; the name is the program's own, with spaces for dashes.
ring-crash-other = O { $name } do Trindle

# Title of the notice that says a program crashed.
ring-crash-stopped = { $name } parou inesperadamente

# Notice when a drive's button was pressed and the drive has gone.
ring-drive-gone = Essa unidade não está mais lá

# Title of the notice when a drive could not be opened; the reason follows under it.
ring-drive-not-opened = Não foi possível abrir { $name }

# Choice for what closing the laptop lid does: sleep.
ring-lid-sleep = Suspender

# Choice for what closing the laptop lid does: hibernate.
ring-lid-hibernate = Hibernar

# Choice for what closing the laptop lid does: lock the screen.
ring-lid-lock = Bloquear a tela

# Choice for what closing the laptop lid does: nothing.
ring-lid-nothing = Nada

# Choice for what closing the laptop lid does: shut down.
ring-lid-shut-down = Desligar

# Reason the system lists beside Trindle's hold on the lid switch (shown by tools that list what stops sleep).
ring-lid-reason = Escolha o que acontece ao fechar a tampa em Configurações, em Energia.

# Screen reader name of the magnifier's glass.
ring-magnify-name = Lupa

# Tip of the lit button that puts the magnifier away.
ring-magnify-stop = Parar de ampliar

# Tip of the microphone button, in the ring and in the bar's menu, that turns the microphone off for every program.
ring-mic-off-tip = Silenciar

# Tip of the same button while the microphone is off; pressing it turns the microphone back on.
ring-mic-on-tip = Ativar som

# Line in the ring when something other than the person pressed the microphone switch on.
ring-mic-own-press = Ligue o microfone de novo com o mouse ou o teclado do próprio computador.

# Line in the ring when the microphone switch could not be changed; the reason follows.
ring-mic-not-changed = O Trindle não conseguiu mudar o interruptor do microfone: { $why }

# Notice when a notification was clicked and no program could be found for it.
ring-goes-no-program = Nenhum programa encontrado

# Notice when a notification was clicked and it was sent by a program Trindle cannot open.
ring-goes-other-program = Enviada por outro programa

# Notice when the program for a clicked notification could not be started.
ring-goes-not-started = Não foi possível iniciá-lo

# Notice after a click on a crash notification: its details were copied for an assistant.
ring-notes-copied = Copiado para um assistente

# Screen reader name of a notification circle.
ring-notes-name = Notificação

# Said when a pinned notification has been held long enough and now follows the pointer.
ring-notes-moving = Movendo a notificação. Solte para largá-la, ou aperte Escape para colocá-la de volta.

# Said when a pinned notification has been dropped or moved by keys.
ring-notes-moved = Movida

# Said when Escape put a held notification back.
ring-notes-put-back = Movimentação cancelada

# Shown in a notification that is not pinned when a key to move it is pressed.
ring-notes-pin-to-move = Fixe para mover

# Choice in Settings, Ring, for how long a notification circle stays.
ring-notify-seconds =
    { $n ->
        [one] { $n } segundo
        [many] { $n } segundos
       *[other] { $n } segundos
    }

# Choice in Settings, Ring: the notification circle stays until it is closed.
ring-notify-until-closed = Até ser fechada

# Time under a notification from yesterday.
ring-notify-yesterday = Ontem { $clock }

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-bottom-right = Embaixo, à direita

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-bottom-left = Embaixo, à esquerda

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-top-left = Em cima, à esquerda

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-top-right = Em cima, à direita

# Title of the notice when a plugin that asks for permissions has been given none.
ring-plugin-needs = { $name } precisa de permissão

# Line under the notice that a plugin needs permission: none of the permissions it asks for are given.
ring-plugin-cannot-work =
    { $asks ->
        [one] Ainda não pode funcionar. A única permissão não foi permitida.
       *[other] Ainda não pode funcionar. Nenhuma das { $asks } permissões foi permitida.
    }

# Said to a screen reader when a notification was copied; $said is what the circle said.
ring-copied-said = Copiado. { $said }

# Title of the notice for ordinary programs that have just reached the network; the program names are under it, and Allow means this is fine.
ring-outside-network = Acessou a rede

# Title of the notice for ordinary programs that have your files open; the program names are under it, and Allow means this is fine.
ring-outside-files = Com arquivos abertos

# Under the title of those two notices: up to three program names, then how many more.
ring-outside-body =
    { $more ->
        [0] { $names }
        [one] { $names } e mais 1
       *[other] { $names } e mais { $more }
    }

# Said under the magnifier when the screen picture it took has the wrong size.
ring-magnify-wrong-size = A imagem tinha o tamanho errado.

# Heading of the box that shows when updates installed by themselves need a restart to finish.
ring-restart-needed = Reinicialização necessária

# Line under that heading.
ring-restart-line = As atualizações foram instaladas automaticamente. Uma reinicialização as conclui.

# Heading of the same box when one of them is a security fix to the kernel, the C library, systemd or OpenSSL.
ring-restart-critical = Atualização crítica

# Line under the critical heading.
ring-restart-critical-line = As atualizações foram instaladas automaticamente. Reiniciar o quanto antes.

# The box's one button: closes it. There is no restart button, as programs may be open.
ring-restart-ok = OK

# Second line of the restart box after automatic updates: the next start asks for the disk password. On a disk still on the security chip's older way the update could not keep the next start for the chip's move; on a moved disk the update brought a new kernel or boot loader.
ring-restart-password = A próxima inicialização pedirá a senha do disco.
ring-clicker-on = Auxiliar de cliques ativado
ring-act-switch-off = Desativar
ring-act-keep = Manter
