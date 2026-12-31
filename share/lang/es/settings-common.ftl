
# machine translated (Spanish), not yet reviewed by a person.

# Said beside a line once its change is saved.
settings-common-saved = Guardado

# Said beside a button that worked, when nothing more is known.
settings-common-done = Hecho

# Words that only say "that worked", in lower case and separated by bars. A line saying one of them under a control that has already moved is left out, as the glow says it. Translate each word, and keep the bars.
settings-common-quiet-words = guardado|hecho|en uso ahora|cambiado|establecido|tomado|añadido|liberado|quitado|almacenado|instalado|actualizado|unido|copiado|predeterminado ahora|reproducido|enviado|conectado|conectando|activado|desactivado|se detiene al 80%|carga hasta el máximo|se inicia al entrar|guardado, pero no se inicia|al día

# Said beside a button that failed, when nothing more is known.
settings-common-not-done = No se hizo

# Tip of the information button at the top of every Settings page.
settings-common-about-page = Acerca de la página

# Tip of the information button on a card: { $name } is the card's heading as it is written.
settings-common-about-card = Acerca de { $name }

# Heading of the question when a name is already taken: { $name } is the name.
settings-common-already-there = { $name } ya existe

# Under the question when more of the same kind wait: how many more.
settings-common-same-for-rest-more =
    { $n ->
        [one] Aplicar al resto ({ $n } más)
       *[other] Aplicar al resto ({ $n } más)
    }

# Label of the switch that answers the same way for all that wait.
settings-common-same-for-rest = Aplicar al resto

# Tip of the button that keeps the one already there.
settings-common-skip = Conservar el existente

# SAFETY: needs a human review before it ships
# Button that replaces the one already there.
settings-common-replace = Reemplazar

# SAFETY: needs a human review before it ships
# Spoken name of the Replace button.
settings-common-replace-spoken = Reemplazar el que ya está por el nuevo

# Heading of the line that shows the new one, in the question about a name already taken.
settings-common-being-brought = El nuevo

# Heading of the line that shows the one already there.
settings-common-already-line = El que ya está

# SAFETY: needs a human review before it ships
# Heading of the line with the Skip and Replace buttons.
settings-common-replace-question = ¿Reemplazar el que ya está?

# At the foot of the window while a change is on trial: how many seconds are left.
settings-common-goes-back =
    { $left ->
        [one] Se deshace en { $left } segundo.
       *[other] Se deshace en { $left } segundos.
    }

# At the foot of the window while a change is on trial: the seconds left, then { $more } such as what Escape does.
settings-common-goes-back-more =
    { $left ->
        [one] Se deshace en { $left } segundo. { $more }
       *[other] Se deshace en { $left } segundos. { $more }
    }

# Button at the foot of the window that undoes the change on trial.
settings-common-go-back-now = Deshacer ahora

# Button at the foot of the window that keeps the change on trial.
settings-common-keep = Conservar

# Heading of the line shown when a page needs a program that is not installed: { $what } is its name.
settings-common-not-available = { $what } no está disponible

# Under that heading: { $package } is the name of the package to install.
settings-common-install-with = Para instalarlo, ejecuta: sudo apt install { $package }

# Red words when a web page could not be opened.
settings-common-no-browser = Trindle no pudo abrir la página web porque no pudo iniciar un navegador.

# Red words when one of Trindle's programs could not be opened: { $name } is its name.
settings-common-could-not-open = No se pudo abrir { $name }.

# Red words when a change could not be kept and nothing more is known.
settings-common-not-saved = No se pudo guardar.

# Red words when an action needs the system's message bus and there is none.
settings-common-no-system-bus = Trindle no pudo hacerlo porque una parte del sistema no responde. Reinicia el equipo y vuelve a intentarlo.

# Red words when an action needs this login's message bus and there is none.
settings-common-no-session-bus = No se pudo hacer porque una parte de la sesión no responde. Cierra sesión, vuelve a iniciarla y prueba otra vez.

# Red words when the window for choosing a file or folder could not be opened.
settings-common-no-chooser = Trindle no pudo abrir la ventana para elegir un archivo o una carpeta. Cierra sesión, vuelve a iniciarla y prueba otra vez.

# Cause given in red words after an action failed: the disk is full.
settings-common-why-full = El disco está lleno.

# Cause given in red words after an action failed: the disk is read only.
settings-common-why-read-only = Trindle no puede escribir en el disco ahora.

# Cause given in red words after an action failed: the part of the system that does it is not running.
settings-common-why-not-running = El servicio que lo hace no se está ejecutando.

# Cause given in red words after an action failed: no answer in time.
settings-common-why-slow = Tardó demasiado en responder. Inténtalo de nuevo.

# SAFETY: needs a human review before it ships
# Cause given in red words after an action failed: the password was not given.
settings-common-why-password = No se dio ninguna contraseña.

# Cause given in red words after an action failed: the account is not allowed.
settings-common-why-not-allowed = La cuenta no puede hacer eso.

# Cause given in red words after an action failed: something needed is missing.
settings-common-why-missing = Falta en el equipo algo necesario.

# Red words after an action failed: { $could_not } is what could not be done and { $cause } why.
settings-common-why-then = { $could_not } { $cause }

# A list of names ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-and = { $rest } y { $last }

# Word drawn in the middle of that picture.
settings-common-ring-name = El anillo
# Word drawn in the middle of that picture.
# Shown instead of settings-common-ring-name when the desktop has the bar.
settings-common-ring-name-bar = La barra

# Red words under the charge limit switch when the laptop's firmware door could not be opened; { $error } is the system's reason.
charge-no-firmware-door = Trindle no pudo acceder a los controles de carga del portátil: { $error }

# Red words under the charge limit switch when the laptop's firmware refused the limit.
charge-firmware-refused = El portátil no aceptó el límite de carga.

# Red words under the charge limit switch on a computer that cannot stop charging early.
charge-not-allowed = El equipo no permite detener la carga antes de tiempo.

# Red words under the charge limit switch when a battery setting file could not be written; { $path } is the file and { $error } the system's reason.
charge-could-not-set = No se pudo establecer { $path }: { $error }

# Heading of the note, shown by the welcome window and the ring, to someone trying Trindle in a virtual machine.
graphics-vm-title = Máquina virtual

# Note to someone in a virtual machine that has 3D graphics; { $machine } is the machine's name.
graphics-vm-body-fast = Trindle se está ejecutando en { $machine }. Funciona bien allí, pero una máquina virtual nunca es tan rápida ni tan fluida como un equipo real. Juzga su velocidad en hardware real.

# Note to someone in a virtual machine without 3D graphics; { $machine } is the machine's name.
graphics-vm-body-slow = Trindle se está ejecutando en { $machine } sin gráficos 3D. El procesador dibuja todo lo que normalmente dibujaría un chip gráfico, así que las ventanas, los vídeos y las páginas web van más lentos que en un equipo real, y Trindle omite sus animaciones. Si el equipo anfitrión lo permite, activa la aceleración 3D en los ajustes de pantalla de la máquina virtual. Marca una gran diferencia. Un equipo real no se ve afectado.
# Short note for the notification card, which cuts long words; { $machine } is the machine's name.
graphics-vm-notice-fast = Se ejecuta en { $machine }. Una máquina virtual es más lenta que un equipo real. Juzga la velocidad en hardware real.
graphics-vm-notice-slow = Se ejecuta en { $machine } sin gráficos 3D, así que va más lento. Activa la aceleración 3D en los ajustes de pantalla de la máquina virtual.

# A list of choices ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-or = { $rest } o { $last }
settings-common-desktop-only = Abre desde el escritorio para cambiarlo
