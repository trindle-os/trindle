
# machine translated (Spanish), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = Contraseña de administrador

# Under the heading: whose password the box is for; the person's name comes in.
polkit-password-for = Contraseña de { $user }

# SAFETY: needs a human review before it ships
# Button that lets the step go ahead once the password is typed.
polkit-allow = Permitir

# SAFETY: needs a human review before it ships
# Button that stops the step and closes the question.
polkit-cancel = Cancelar

# Said when the password typed is not accepted, and the question is asked again.
polkit-not-accepted = Contraseña incorrecta. Inténtalo de nuevo.

# Name a screen reader speaks for the password question window.
polkit-spoken = Contraseña

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] Hay otra solicitud esperando.
       *[other] Hay { $n } solicitudes más esperando.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Unidades necesita la contraseña de un administrador para hacer una instantánea antes de liberar espacio.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Unidades necesita la contraseña de un administrador para desactivar el archivo de intercambio mientras libera espacio.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Unidades necesita la contraseña de un administrador para volver a activar el archivo de intercambio.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = Activar la actualización automática

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = Desactivar la actualización automática

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = Añadir a la persona { $name }
polkit-step-password = Cambiar la contraseña de { $name }
polkit-step-admin-on = Hacer administrador a { $name }
polkit-step-admin-off = Quitar el rol de administrador a { $name }
polkit-step-delete = Eliminar a la persona { $name } y sus archivos
polkit-step-face = Cambiar la imagen de { $name }
polkit-step-face-remove = Quitar la imagen de { $name }
polkit-step-hands-clicker = Mantener la ayuda para hacer clic activada al iniciar sesión
polkit-step-hands-plugin = Guardar la elección de ratón y teclado para { $name }
polkit-step-chip-reseal = Renovar el desbloqueo del disco por chip
polkit-step-locale = Añadir el idioma { $name }
polkit-step-locale-remove = Quitar el idioma { $name }
polkit-step-hostname = Cambiar el nombre del equipo a { $name }
polkit-step-apt-refresh = Buscar actualizaciones de Debian
polkit-step-apt-upgrade = Actualizar los paquetes de Debian y Trindle
polkit-step-apt-upgrade-named =
    { $count ->
        [one] Actualizar el paquete de Debian { $names } y Trindle
       *[other] Actualizar { $count } paquetes de Debian y Trindle: { $names }
    }
polkit-step-apt-upgrade-debian = Actualizar los paquetes de Debian
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Actualizar el paquete de Debian { $names }
       *[other] Actualizar { $count } paquetes de Debian: { $names }
    }
polkit-step-apt-upgrade-trindle = Actualizar Trindle
polkit-step-source-add = Instalar { $name }
polkit-step-source-custom = Añadir la fuente de software { $name }
polkit-step-source-remove = Quitar { $name }
polkit-step-charge-limit-on = Limitar la carga al 80 %
polkit-step-charge-limit-off = Permitir la carga hasta el 100 %
polkit-step-boot-menu-shown = Mostrar el menú de arranque
polkit-step-boot-menu-hidden = Ocultar el menú de arranque
polkit-step-update-checks-on = Activar la búsqueda de actualizaciones
polkit-step-update-checks-off = Desactivar la búsqueda de actualizaciones
polkit-step-security-updates-on = Activar las actualizaciones de seguridad automáticas
polkit-step-security-updates-off = Desactivar las actualizaciones de seguridad automáticas
polkit-step-radio-wifi = Activar el Wi-Fi
polkit-step-radio-bluetooth = Activar Bluetooth
polkit-step-bluetooth-off = Desactivar Bluetooth
polkit-step-bluetooth-hide = Ocultar el ordenador a otros dispositivos
polkit-step-firewall-sharing-on = Permitir que otros equipos accedan a las carpetas compartidas
polkit-step-firewall-sharing-off = Impedir que otros equipos accedan a las carpetas compartidas
polkit-step-firewall-on = Activar el cortafuegos
polkit-step-firewall-off = Desactivar el cortafuegos
polkit-step-firewall-plugin = Abrir puertos del cortafuegos para el complemento { $name }
polkit-step-firewall-plugin-close = Cerrar puertos del cortafuegos del complemento { $name }
polkit-step-firewall-port-open = Abrir el puerto { $name } del cortafuegos
polkit-step-firewall-port-close = Cerrar el puerto { $name } del cortafuegos
polkit-step-firmware-update = Actualizar el firmware
polkit-step-firmware-update-named = Actualizar el firmware de { $names }
polkit-step-tailscale-on = Activar Tailscale
polkit-step-tailscale-off = Desactivar Tailscale
polkit-step-remove = Quitar { $name }
polkit-step-install = Instalar { $name }
polkit-step-flatpak-on = Instalar Flatpak
polkit-step-flatpak-off = Quitar Flatpak y sus aplicaciones
polkit-step-wifi-driver-install = Instalar el controlador Wi-Fi
polkit-step-dns-on = Activar el DNS privado
polkit-step-dns-off = Desactivar el DNS privado
polkit-step-dns-allow = No bloquear nunca { $name }
polkit-step-dns-block = Volver a bloquear { $name }
polkit-step-dns-provider = Usar { $name } para el DNS privado
polkit-step-plugin-catalogue-restart = Reiniciar el catálogo de complementos
polkit-step-snapshot-create = Crear instantánea
polkit-step-snapshot-delete = Eliminar la instantánea { $name }
polkit-step-snapshot-restore = Restaurar la instantánea { $name }
polkit-step-snapshot-forget = Eliminar el sistema conservado tras restaurar
polkit-step-zram-on = Activar la memoria comprimida
polkit-step-zram-off = Desactivar la memoria comprimida
polkit-step-home-snapshots-on = Activar las instantáneas de la carpeta personal
polkit-step-home-snapshots-off = Desactivar las instantáneas de la carpeta personal
polkit-step-home-snapshots-keep = Cambiar cuánto se conservan las instantáneas de la carpeta personal
polkit-step-home-snapshots-clear = Eliminar todas las instantáneas de la carpeta personal
polkit-step-split-lock-on = Activar la ralentización por bloqueo dividido
polkit-step-split-lock-off = Desactivar la ralentización por bloqueo dividido
polkit-step-games-drive = Usar la unidad para juegos
polkit-step-games-drive-forget = Dejar de usar la unidad para juegos
polkit-step-voice-install = Instalar Voice
polkit-step-voice-remove = Quitar Voice
polkit-step-voice-tools-remove = Quitar las herramientas de Voice
polkit-step-mount = Montar el recurso compartido { $name }
polkit-step-unmount = Desmontar el recurso compartido { $name }
polkit-step-unmount-all = Desmontar todos los recursos compartidos
polkit-step-sharing-setup = Configurar el uso compartido de carpetas
polkit-step-sharing-password = Cambiar la contraseña de uso compartido
polkit-step-read-only-on = Activar la protección del sistema
polkit-step-read-only-off = Desactivar la protección del sistema
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Cambiar la configuración del sistema
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } y { $n } más
## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = Ejecutar { $name } como administrador
# The live system's installer asking for the password.
polkit-run-installer = Instalar Trindle
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = Ejecutar el complemento { $name } como administrador
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (solicitado por { $asker })
# When only the program that asked is known.
polkit-asked-only-by = Acceso de administrador para { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = Iniciar sesión de { $name } automáticamente

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = Dejar de iniciar sesión de { $name } automáticamente

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Mover el desbloqueo del disco al chip

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Establecer la contraseña del disco

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Mostrar el código del teléfono
polkit-step-chip-repair = Reparar archivos de arranque
polkit-step-smb-new = Abrir una carpeta compartida de un equipo que no se ha usado antes
polkit-step-smb-outside = Abrir una carpeta compartida fuera de la red local
polkit-step-hands-clicker-off = Desactivar la ayuda para hacer clic
polkit-step-hands-plugin-drop = Quitar la elección de ratón y teclado para { $name }

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = Activar la lectura en voz alta
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = Activar el teclado en pantalla
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = Tratar { $name } como un teclado o ratón real
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = Vincular { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Vincular teclado { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Vincular ratón { $name }
polkit-ask-forget = Quitar { $name }
polkit-pair-code = Escribir en el teclado y pulsar Intro
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = Hacer visible el ordenador para otros dispositivos
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = Dejar que { $name } controle el teclado, el ratón y el portapapeles
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = Dejar que { $name } comparta el ratón y el teclado con otro ordenador
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = Compartir { $name } con programas de IA
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = Contraseña
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = No se introdujo la contraseña
