# machine translated (Spanish), not yet reviewed by a person.

# Title of the low battery warning card, and the line under Charging when the charger goes in.
ring-battery-at = Batería al { $pct }%

# Line under the low battery warning's title.
ring-battery-plug-in = Conecta el cargador pronto.

# Title of the card that shows for a few seconds when the charger goes in.
ring-battery-charging = Cargando

# Title of the card that shows for a few seconds when the charger comes out.
ring-battery-unplugged = Cargador desconectado

# Line under the title when the charger comes out.
ring-battery-running = Funcionando con la batería, al { $pct }%

# Choice on the snooze page of a notification circle (how long to put it off).
ring-snooze-10-minutes = 10 minutos

# Choice on the snooze page of a notification circle.
ring-snooze-1-hour = 1 hora

# Choice on the snooze page of a notification circle.
ring-snooze-6-hours = 6 horas

# Choice on the snooze page of a notification circle.
ring-snooze-next-morning = A la mañana siguiente

# Tip and screen reader name of the snooze choice for ten minutes.
ring-snooze-for-10-minutes = Posponer 10 minutos

# Tip and screen reader name of the snooze choice for an hour.
ring-snooze-for-1-hour = Posponer 1 hora

# Tip and screen reader name of the snooze choice for six hours.
ring-snooze-for-6-hours = Posponer 6 horas

# Tip and screen reader name of the snooze choice for the next morning.
ring-snooze-for-next-morning = Posponer hasta la mañana

# Tip of the button on the snooze page that goes back to the notification's message.
ring-act-back = Volver al mensaje

# Tip of the pin button when the notification is already pinned.
ring-act-unpin = Desfijar

# Tip of the pin button on a notification circle: keeps it until closed.
ring-act-pin = Fijar

# Tip of the button on a notification circle that opens the snooze choices.
ring-act-snooze = Posponer

# SAFETY: needs a human review before it ships
# Tip of the button on the stack of notification circles that clears them all.
ring-act-clear-all = Quitar todo

# Tip of the copy button for a moment after the message was copied.
ring-act-copied = Copiado

# Tip of the button on a notification circle that copies its message.
ring-act-copy = Copiar mensaje

# Line under the title of the notice that says one of Trindle's programs crashed.
ring-crash-click = Haz clic para copiar los detalles para un asistente.

# Name of Trindle's own main program in the crash notice.
ring-crash-trindle = Trindle

# Name of the desktop part in the crash notice.
ring-crash-desktop = El escritorio de Trindle

# Name of the login screen in the crash notice.
ring-crash-greeter = La pantalla de inicio de sesión de Trindle

# Name of the lock screen in the crash notice.
ring-crash-lock = La pantalla de bloqueo de Trindle

# Name of Settings in the crash notice.
ring-crash-settings = Ajustes de Trindle

# Name of Apps in the crash notice.
ring-crash-apps = Aplicaciones de Trindle

# Name of any other Trindle program in the crash notice; the name is the program's own, with spaces for dashes.
ring-crash-other = { $name } de Trindle

# Title of the notice that says a program crashed.
ring-crash-stopped = { $name } se detuvo de forma inesperada

# Notice when a drive's button was pressed and the drive has gone.
ring-drive-gone = Esa unidad ya no está

# Title of the notice when a drive could not be opened; the reason follows under it.
ring-drive-not-opened = No se pudo abrir { $name }

# Choice for what closing the laptop lid does: sleep.
ring-lid-sleep = Suspender

# Choice for what closing the laptop lid does: hibernate.
ring-lid-hibernate = Hibernar

# Choice for what closing the laptop lid does: lock the screen.
ring-lid-lock = Bloquear la pantalla

# Choice for what closing the laptop lid does: nothing.
ring-lid-nothing = Nada

# SAFETY: needs a human review before it ships
# Choice for what closing the laptop lid does: shut down.
ring-lid-shut-down = Apagar

# Reason the system lists beside Trindle's hold on the lid switch (shown by tools that list what stops sleep).
ring-lid-reason = Elige qué pasa al cerrar la tapa en Ajustes, en Energía.

# Screen reader name of the magnifier's glass.
ring-magnify-name = Lupa

# Tip of the lit button that puts the magnifier away.
ring-magnify-stop = Dejar de ampliar

# Tip of the microphone button, in the ring and in the bar's menu, that turns the microphone off for every program.
ring-mic-off-tip = Silenciar

# Tip of the same button while the microphone is off; pressing it turns the microphone back on.
ring-mic-on-tip = Activar sonido

# Line in the ring when something other than the person pressed the microphone switch on.
ring-mic-own-press = Vuelve a encender el micrófono con el ratón o el teclado del propio equipo.

# Line in the ring when the microphone switch could not be changed; the reason follows.
ring-mic-not-changed = Trindle no pudo cambiar el interruptor del micrófono: { $why }

# Notice when a notification was clicked and no program could be found for it.
ring-goes-no-program = No se encontró ningún programa

# Notice when a notification was clicked and it was sent by a program Trindle cannot open.
ring-goes-other-program = Enviada por otro programa

# Notice when the program for a clicked notification could not be started.
ring-goes-not-started = No se pudo iniciar

# Notice after a click on a crash notification: its details were copied for an assistant.
ring-notes-copied = Copiado para un asistente

# Screen reader name of a notification circle.
ring-notes-name = Notificación

# Said when a pinned notification has been held long enough and now follows the pointer.
ring-notes-moving = Moviendo la notificación. Suelta para dejarla o pulsa Escape para devolverla.

# Said when a pinned notification has been dropped or moved by keys.
ring-notes-moved = Movida

# Said when Escape put a held notification back.
ring-notes-put-back = Movimiento cancelado

# Shown in a notification that is not pinned when a key to move it is pressed.
ring-notes-pin-to-move = Fijar para mover

# Choice in Settings, Ring, for how long a notification circle stays.
ring-notify-seconds =
    { $n ->
        [one] { $n } segundo
       *[other] { $n } segundos
    }

# Choice in Settings, Ring: the notification circle stays until it is closed.
ring-notify-until-closed = Hasta cerrarla

# Time under a notification from yesterday.
ring-notify-yesterday = Ayer { $clock }

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-bottom-right = Abajo a la derecha

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-bottom-left = Abajo a la izquierda

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-top-left = Arriba a la izquierda

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-top-right = Arriba a la derecha

# Title of the notice when a plugin that asks for permissions has been given none.
ring-plugin-needs = { $name } necesita permiso

# Line under the notice that a plugin needs permission: none of the permissions it asks for are given.
ring-plugin-cannot-work =
    { $asks ->
        [one] Aún no puede funcionar. Su único permiso no está permitido.
       *[other] Aún no puede funcionar. Ninguno de los { $asks } permisos está permitido.
    }

# Said to a screen reader when a notification was copied; $said is what the circle said.
ring-copied-said = Copiado. { $said }

# Title of the notice for ordinary programs that have just reached the network; the program names are under it, and Allow means this is fine.
ring-outside-network = Ha llegado a la red

# Title of the notice for ordinary programs that have your files open; the program names are under it, and Allow means this is fine.
ring-outside-files = Tiene archivos abiertos

# Under the title of those two notices: up to three program names, then how many more.
ring-outside-body =
    { $more ->
        [0] { $names }
        [one] { $names } y 1 más
       *[other] { $names } y { $more } más
    }

# Said under the magnifier when the screen picture it took has the wrong size.
ring-magnify-wrong-size = La imagen tenía un tamaño incorrecto.

# Heading of the box that shows when updates installed by themselves need a restart to finish.
ring-restart-needed = Reinicio necesario

# Line under that heading.
ring-restart-line = Las actualizaciones se instalaron automáticamente. Un reinicio las completa.

# Heading of the same box when one of them is a security fix to the kernel, the C library, systemd or OpenSSL.
ring-restart-critical = Actualización crítica

# Line under the critical heading.
ring-restart-critical-line = Las actualizaciones se instalaron automáticamente. Reiniciar lo antes posible.

# The box's one button: closes it. There is no restart button, as programs may be open.
ring-restart-ok = Aceptar

# Second line of the restart box after automatic updates: the next start asks for the disk password. On a disk still on the security chip's older way the update could not keep the next start for the chip's move; on a moved disk the update brought a new kernel or boot loader.
ring-restart-password = El próximo arranque pedirá la contraseña del disco.
ring-clicker-on = Ayuda para hacer clic activada
ring-act-switch-off = Desactivar
ring-act-keep = Mantener
