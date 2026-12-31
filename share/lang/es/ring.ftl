
# machine translated (Spanish), not yet reviewed by a person.

# Tip and name of the round button that closes or puts away a ring panel, a notice or a battery card.
ring-close = Cerrar

# Tip and name of a button that opens what is shown (a notification's drive, a notification's program).
ring-open = Abrir

# Name of the line or button that opens Settings from the ring (plugin menus, the ring's own tools).
ring-settings = Ajustes


# Line of a plugin's tray icon menu that shows its floating button again after it was closed.
ring-float-show = Mostrar botón

# Button of the small window a plugin's menu line opens to ask for words: runs the line with the words typed.
ring-float-ask-save = Guardar

# Button of the same window: shuts it and runs nothing.
# SAFETY: needs a human review before it ships
ring-float-ask-cancel = Cancelar

# First line of the ring's --help, printed in a terminal.
ring-cli-usage = Uso:

# Second line of the ring's --help, printed in a terminal: the command and where options go; the command's name is filled in.
ring-cli-command = { $program } [OPCIÓN…]

# Line of the ring's --help, printed in a terminal, above the list of options.
ring-cli-options = Opciones:

# Help for the ring's --say option, printed in a terminal.
ring-cli-say = Ejecutar un comando de voz desde texto, sin usar micrófono

# Help for the ring's --background option, printed in a terminal.
ring-cli-background = Iniciar sin mostrarse, para que la primera apertura sea instantánea

# Help for the ring's --show-desktop option, printed in a terminal.
ring-cli-show-desktop = Ocultar todas las ventanas para mostrar el escritorio, o volver a traerlas (Super+D)

# Help for the ring's --listen option, printed in a terminal.
ring-cli-listen = Abrir el anillo ya escuchando un comando de voz, como hace un atajo de teclado
# Help for the ring's --listen option, printed in a terminal.
# Shown instead of ring-cli-listen when the desktop has the bar.
ring-cli-listen-bar = Abrir el menú de la barra ya escuchando un comando de voz, como hace un atajo de teclado

# Help for the ring's --all option, printed in a terminal.
ring-cli-all = Abrir el anillo con todas las aplicaciones mostradas alrededor
# Help for the ring's --all option, printed in a terminal.
# Shown instead of ring-cli-all when the desktop has the bar.
ring-cli-all-bar = Abrir el menú de la barra con todas las aplicaciones mostradas

# Help for the ring's --power option, printed in a terminal.
ring-cli-power = Abrir las opciones de energía del anillo: cerrar sesión, reiniciar y apagar
# Help for the ring's --power option, printed in a terminal.
# Shown instead of ring-cli-power when the desktop has the bar.
ring-cli-power-bar = Abrir las opciones de energía de la barra: cerrar sesión, reiniciar y apagar

# Help for the ring's --favourites option, printed in a terminal.
ring-cli-favourites = Abrir la página de favoritos en Ajustes

# Help for the ring's --restyle option, printed in a terminal.
ring-cli-restyle = Aplicar de inmediato un aspecto nuevo desde Ajustes (claro u oscuro, o un color de acento nuevo)

# Help for the ring's --corners option, printed in a terminal.
ring-cli-corners = Volver a configurar los puntos táctiles de las esquinas superiores

# Help for the ring's --notes option, printed in a terminal.
ring-cli-notes = Pasar el control del teclado a las notificaciones de la pantalla (Super+N)

# Help for the ring's --float option, printed in a terminal.
ring-cli-float = Pasar el control del teclado a un botón flotante de un complemento y luego al siguiente (Super+B)

# Error printed in a terminal when the ring is given an option it does not know.
ring-cli-unknown = opción desconocida { $option }

# Error printed in a terminal when --say is given no words.
ring-cli-missing-say = falta el argumento de --say
# Error printed in a terminal when --say or --listen is run other than by a keyboard shortcut.
ring-cli-key-only = --say y --listen solo funcionan desde un atajo de teclado

# SAFETY: needs a human review before it ships
# Tip of the round button on an app's menu that removes the app.
ring-uninstall = Desinstalar

# SAFETY: needs a human review before it ships
# Line that replaces the uninstall button while the app is being removed.
ring-uninstalling = Desinstalando

# SAFETY: needs a human review before it ships
# Line that replaces the uninstall button once the app is removed.
ring-uninstalled = Desinstalada

# SAFETY: needs a human review before it ships
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
ring-take-off = Quitar del anillo
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
# Shown instead of ring-take-off when the desktop has the bar.
ring-take-off-bar = Quitar de la barra

# SAFETY: needs a human review before it ships
# Line that replaces that button while the app is being taken off the ring.
ring-taking-off = Quitando

# SAFETY: needs a human review before it ships
# Line that replaces that button once the app is off the ring.
ring-taken-off = Quitada

# Name of the ring's round button that opens Apps.
ring-tool-apps = Aplicaciones

# Name of the ring's round button that opens Activity.
ring-tool-activity = Actividad

# Name of the ring's round button that opens Drives.
ring-tool-drives = Unidades

# Name of the ring's round button that takes a screenshot.
ring-tool-screenshot = Captura de pantalla

# Name of the ring's round button that opens the clipboard page.
ring-tool-clipboard = Portapapeles

# Name of the ring's round button that opens the notifications page.
ring-tool-notifications = Notificaciones

# Name of the ring's round button that starts the magnifier.
ring-tool-magnifier = Lupa

# Name of the ring's round button that picks a colour from the screen.
ring-tool-eye-dropper = Cuentagotas

# Name of the ring's round button that opens the report a problem window.
ring-tool-report = Informar de un problema o enviar comentarios

# Line in the ring when the item that was pressed is not there any more.
ring-gone = Eso ya no está.

# Line in the ring when nothing could open the item that was pressed.
ring-could-not-open = Trindle no puede abrir eso.

# Line in the ring while it listens to a spoken command.
ring-listening = Escuchando… Di una orden.

# Line in the ring while it works out what was said.
ring-working-out = Procesando…

# Answer to the spoken command to close windows when none are open.
ring-nothing-to-close = Nada que cerrar

# Answer to the spoken question what the time is: the time as 24 hour clock, then the weekday, day and month.
ring-voice-time = Son las { $time } del { $date }

# Answer to the spoken command to change brightness when the screen has no brightness control.
ring-brightness-fixed = El brillo no se puede cambiar desde el anillo
# Answer to the spoken command to change brightness when the screen has no brightness control.
# Shown instead of ring-brightness-fixed when the desktop has the bar.
ring-brightness-fixed-bar = El brillo no se puede cambiar desde la barra

# Answer to the spoken command for the on-screen keyboard when it is not installed.
ring-keyboard-missing = El teclado en pantalla no está instalado

# Screen reader name of the ring of open windows.
ring-open-windows = Ventanas abiertas

# Tip of the button on a window's menu that brings a minimised window back.
ring-window-restore = Restaurar

# Tip of the button on a window's menu that minimises it.
ring-window-minimise = Minimizar

# Tip of the button on a window's menu that brings a maximised window back to its size.
ring-window-restore-size = Restaurar tamaño

# Tip of the button on a window's menu that maximises it.
ring-window-maximise = Maximizar

# Tip of the button on a window's menu that moves the window to another desktop; { $n } is that desktop's number.
ring-window-move-desktop = Mover al escritorio { $n }
# Tip of the marked button on a window's menu for the desktop the window is on; { $n } is its number.
ring-window-on-desktop = En el escritorio { $n }
# Tip of the ring's desktops button; { $n } is the desktop showing and { $count } how many there are.
ring-desktops = Escritorio { $n } de { $count }
# Tip of a button in the ring's card of desktops that goes to that desktop; { $n } is its number.
ring-desktop-go = Ir al escritorio { $n }
# SAFETY: needs a human review before it ships
# Tip of the button on a window's menu that stops a program that does not answer.
ring-window-force-close = Forzar cierre

# Name and screen reader name of the button in the ring that shows every app.
ring-all-apps = Todas las aplicaciones
ring-bar-letters = Aplicaciones por letra inicial

# Name of the ring's round button that opens the power page.
ring-power = Energía

# Screen reader description of the ring's power button.
ring-power-spoken = Cerrar sesión, reiniciar o apagar

# Screen reader name of the ring's results while something is typed.
ring-finding = Buscando { $typed }

# Screen reader name of the time and date in the middle of the ring; pressing it opens Settings, Date and time.
ring-date-time = Fecha y hora

# Tip of the button on an app's menu that opens another window of an app already running.
ring-new-window = Ventana nueva

# SAFETY: needs a human review before it ships
# Tip of the button on an app's menu that closes its windows.
ring-close-window =
    { $n ->
        [one] Cerrar ventana
       *[other] Cerrar las { $n } ventanas
       [many] Cerrar las { $n } ventanas
    }

# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
ring-star-unpin = Quitar del anillo
# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
# Shown instead of ring-star-unpin when the desktop has the bar.
ring-star-unpin-bar = Quitar de la barra

# Tip of the star on the menu of a favourite app: removes it from the favourites.
ring-star-remove = Quitar de favoritos

# Tip of the star on the menu of an app: adds it to the favourites.
ring-star-add = Añadir a favoritos

# Screen reader name of the red button that shows why an uninstall failed.
ring-not-done = Mostrar motivo

# Note on an app's menu when the middle of the ring has no room for another favourite; the number is how many it holds.
ring-middle-full = Máximo de { $n } favoritos alcanzado

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: lock the screen.
ring-power-lock = Bloquear

# Choice on the ring's power page: start the screensaver.
ring-power-screensaver = Salvapantallas

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: put the computer to sleep.
ring-power-suspend = Suspender

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: hibernate.
ring-power-hibernate = Hibernar

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: log out.
ring-power-log-out = Cerrar sesión

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: restart the computer.
ring-power-restart = Reiniciar

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: turn the computer off.
ring-power-shut-down = Apagar

# SAFETY: needs a human review before it ships
# Line in the ring when a spoken or typed power choice needs a click to confirm.
ring-power-only-click = Haz clic para confirmar.

# Line in the ring when something other than the person tried to shut the computer down.
ring-power-only-own = Apaga con el ratón o el teclado del propio equipo.

# SAFETY: needs a human review before it ships
# Line in the ring when the power page closed because a program pressed a key.
ring-power-closed = La página de energía se cerró porque un programa envió una pulsación de tecla.

# Said in the middle of the ring when Close is chosen on a plugin's icon and none of its windows are open.
ring-plugin-not-open = Nada abierto que cerrar

ring-startup-add = Iniciar al arrancar la sesión

ring-startup-remove = Dejar de iniciar al arrancar la sesión

# Help for the option that opens the shortcut list, or closes it when it is showing.
ring-cli-shortcuts = Mostrar u ocultar la lista de atajos de teclado (Super y K, salvo cambio en Ajustes)

# Tip on the app menu's red button when removing the app did not work.
ring-uninstall-failed = No se pudo desinstalar.

# Shorter name of the Sound and video piece of All apps, for when the full name does not fit along it.
ring-category-media-short = Sonido

# Line in the ring when a spoken command, such as turning the sound down, did not work.
ring-voice-failed = No se pudo ejecutar esa orden.

# Said under the ring when sleep, log out, restart or shut down is pressed while Trindle is being installed.
ring-power-installing = Se está instalando Trindle. Espera a que termine.

# Help for the option that moves the keyboard onto the bar.
ring-cli-bar = Pasar el control del teclado a la barra, cuando está en uso (Super+T)

# Screen reader name of the bar.
ring-bar = Barra

# Choice on the right click of a tool in the bar's tools list: take it out of the list.
ring-bar-hide = Ocultar

# Tip and screen reader name of the bar button with a spanner, which opens the list of tools; also the list's name.
ring-bar-tools = Herramientas
# Choice on the right click of a hidden tool in the bar's tools list: list it again.
ring-bar-unhide = Mostrar
# Tip of the eye at the top of the bar's tools list, which shows the hidden tools too, greyed; and while they show.
ring-bar-eye-on = Mostrar ocultas
ring-bar-eye-off = Ocultar ocultas
# Said by the screen reader after the name of a hidden tool in the bar's tools list.
ring-bar-hidden-said = oculta

# Tip and screen reader name of the bar button with a star and a list, which opens the list of every favourite; also the list's name.
ring-bar-favourites = Favoritos
# Tip of the button at the head of a favourite's menu with the bar: keep it on the bar as an icon, or take it off (it stays a favourite).
ring-bar-keep = Mantener en la barra
ring-bar-take-off = Quitar de la barra
# Said by the screen reader after the name of a favourite kept on the bar, in the favourites list.
ring-bar-kept-said = en la barra
# Red line above the bar when a tool was hidden or put back but the choice could not be saved, so the strip is as it was.
ring-bar-tools-not-kept = No se guardó. La barra sigue como estaba.

# Choice on the menu of a tray icon the bar does not show: put it back on the bar.
ring-bar-add = Mostrar

# Said by the screen reader after a window's title on the bar, parted by commas: the window is in front, put away, or asking to be looked at.
ring-bar-window-front = al frente

ring-bar-window-minimised = minimizada

ring-bar-window-attention = pide atención

# Tip of the button at the end of the bar's windows when they do not all fit; it opens the rest.
ring-bar-more-windows =
    { $count ->
        [one] Una ventana más
       *[other] { $count } ventanas más
    }

# Screen reader name of the clock on the bar: the time, then the date.
ring-bar-clock = { $time }, { $date }

# Screen reader name of the bar's menu of apps.
ring-bar-menu = Aplicaciones

# Tip of the app menu button that starts the app on the second graphics card; shown only on a computer with two.
ring-other-gpu = Usar la otra tarjeta gráfica
ring-layout = Distribución: { $name }
