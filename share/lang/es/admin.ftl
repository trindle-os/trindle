
# machine translated (Spanish), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = Ese nombre de usuario no se puede usar.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = Ese nombre de usuario es demasiado largo.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = No hay ninguna persona llamada { $name }.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name } es una cuenta del sistema, así que Trindle no la ha cambiado.

# Red words in Settings when no password reached the helper that sets it.
admin-password-none = No se indicó ninguna contraseña.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
admin-password-short =
    { $n ->
        [one] La contraseña necesita al menos { $n } carácter.
       *[other] La contraseña necesita al menos { $n } caracteres.
    }

# Red words in Settings when a new password has a line break in it.
admin-password-line-break = Una contraseña no puede tener saltos de línea.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } ya existe.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
admin-user-only-admin = { $name } es el único administrador, así que debe seguir siéndolo.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = La cuenta con la sesión iniciada no se puede eliminar.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
admin-delete-picture-kept = Trindle eliminó la cuenta de { $name }, pero no pudo quitar su imagen de la pantalla de inicio de sesión: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = Esa imagen es demasiado grande.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = Esa no es una imagen creada por Trindle.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle no pudo dar acceso a la carpeta de imágenes a la pantalla de inicio de sesión: { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = Ese no es un nombre de idioma.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle no pudo leer la lista de idiomas de Debian: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian no reconoce el idioma { $code }.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = Un nombre de equipo solo puede usar letras, números y guiones. Puede tener hasta 63 caracteres y no puede empezar ni terminar con un guion.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = El límite de carga está activado por ahora, pero se pierde al apagar el equipo: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = La carga completa está activada por ahora, pero el límite vuelve la próxima vez que arranque el equipo: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
admin-sharing-still-on = Otros equipos aún pueden conectarse, porque Trindle no pudo desactivar el uso compartido: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = Ese no es un ID de complemento.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = No existe esa persona.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = Esa persona no tiene carpeta.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Trindle no pudo guardar la lista de complementos permitidos: { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = No existe ese complemento.

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = No se actualizó nada. Trindle no pudo saber qué versión suya está instalada, así que no pudo dejar fuera su propia actualización.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = Instalando las actualizaciones

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = Esperando unos minutos tras la última actualización

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = Ordenando

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Instalando Trindle

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = Ese no es el nombre de un paquete.

# Red words when the package to remove is not installed.
admin-package-not-installed = Ese paquete no está instalado.

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = Ese no es un dispositivo que fwupd conozca.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle no sabe quién pidió activar Tailscale.

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = El bloqueo no se inició a tiempo.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = El bloqueo no está del todo desactivado: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle no pudo restaurar { $path }: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = Ese no es un nombre de sitio.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = No existe ese servidor.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } se detuvo antes de tener todo lo que necesitaba, así que el trabajo no ha terminado: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } falló.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
admin-file-not-removed = Trindle no pudo quitar { $path }: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = No se cambió nada, porque Trindle no pudo leer { $path }: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle tampoco pudo dejar las cosas como estaban: { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = Esa duración no es una de las opciones.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle no encuentra las instantáneas de la carpeta personal.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = Hay un archivo donde debería estar la carpeta de las instantáneas de la carpeta personal.

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle no sabe quién lo pidió.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = Solo funciona con pkexec.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = Ese no es el nombre de un equipo.

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = Ese no es el nombre de una carpeta compartida.

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = Esa no es la dirección de un equipo.

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = Esa no es la ruta de una carpeta compartida.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = Aquí solo se pueden cerrar las carpetas compartidas propias.

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = No hay ninguna carpeta compartida abierta ahí.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Algo ha modificado { $path } desde que Trindle lo preparó, así que no hay nada conectado ahí.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } no está como lo dejó Trindle.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = Hay demasiadas carpetas compartidas abiertas.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } no está instalado. Viene en el paquete { $package } de Debian.

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle no pudo leer los datos de inicio de sesión.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle no pudo leer lo que está montado: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = Un programa todavía está usando algo de la carpeta. Cierra el programa y vuelve a intentarlo.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = Ese equipo no responde. La carpeta compartida se cierra al cerrar la sesión.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = Se requiere la contraseña de administrador para un equipo fuera de la red local.

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = Ese no es un identificador de usuario.

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle no pudo crear el grupo sambashare.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Obteniendo Samba

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = Configurando el uso compartido

# Red words in Settings when a sharing password is set before sharing is set up.
admin-sharing-not-set-up = El uso compartido aún no está configurado. Comparte primero una carpeta.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = El equipo aún es visible en la red: { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = Ese no es un número de instantánea.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = Creada en Ajustes

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle no pudo saber en qué disco está el sistema.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = El sistema no está en un subvolumen Btrfs propio, así que Trindle no puede cambiarlo por una instantánea.

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle no pudo obtener la clave de firma de { $url }.

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = Esa dirección no devolvió una clave de firma.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = La clave de firma de { $url } no coincide con la clave conocida. No se añadió nada.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = No se cambió nada, porque Trindle no pudo leer { $path }: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = Obteniendo su clave de firma

# Second line of the progress while a source is added.
admin-step-adding-source = Añadiéndola y leyendo su lista

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle no pudo usar la fuente. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle no pudo usar la fuente, así que la quitó de nuevo. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
admin-source-tailscale-operator = { $user } aún no puede activarlo ni desactivarlo: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle no pudo iniciarlo para { $user }: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
admin-source-claude-kvm = Trindle no pudo permitir a { $user } usar máquinas virtuales, que Cowork necesita: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
admin-source-docker = Trindle no pudo permitir a { $user } usarlo sin contraseña: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } está instalado, pero Trindle no pudo terminar de configurarlo: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = Instalándolo

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = Esa no es una de las fuentes preparadas.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } no está hecho para ese tipo de equipo ({ $arch }).

# Last line of the progress while a program is installed.
admin-step-setting-up = Configurándolo

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = Cada dirección debe ser una dirección web sencilla que empiece por https://.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = La suite y los componentes deben ser palabras sencillas.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = Ese no es un nombre de paquete.

# First line of the progress while a source and its program are taken away.
admin-step-removing = Quitándolo

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = Leyendo de nuevo las listas

# Red words in Apps when the source to remove was not added by Trindle.
admin-source-not-ours = Aquí solo se pueden quitar las fuentes que añadió Trindle.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = La fuente sigue ahí: { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = La instantánea { $n } no está en el disco.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
admin-restore-not-ready = No se cambió nada, porque Trindle no pudo preparar la instantánea. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
admin-restore-aside = Trindle no pudo apartar el sistema actual: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
admin-restore-stranded = El sistema actual ahora se llama { $aside } en lugar de { $sub }, y el equipo no arrancará hasta que vuelva a llamarse { $sub }: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
admin-restore-snapshots-across = Trindle no pudo pasar las instantáneas: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
admin-restore-in-place = Trindle no pudo colocar la instantánea: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle no pudo actualizar la lista de sistemas que se apartaron: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
admin-restore-not-removed = Trindle no pudo quitar { $names }.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = Se quitó lo que ya no hacía falta: { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = No se instalaron todas las actualizaciones. Retenidas: { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = { $feature } está desactivada porque su controlador ({ $driver }, DKMS) todavía no se puede compilar para el nuevo núcleo de Linux.

admin-driver-off = El controlador ({ $driver }, DKMS) todavía no se puede compilar para el nuevo núcleo de Linux. Las funciones que lo necesitan están desactivadas.

# Said once after the drivers that are off.
admin-driver-off-rest = El núcleo y el resto de la actualización se instalaron.

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = la cámara virtual

admin-language-in-use = { $code } es el idioma con el que arranca el equipo, así que no se puede quitar.

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = No hay ralentización por bloqueo dividido que desactivar.

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle no encontró esa unidad, o es la unidad del sistema.

# The drive could not be closed where it was open.
admin-games-drive-busy = La unidad está en uso. Cierra los archivos o programas que haya abiertos en ella e inténtalo de nuevo: { $why }

# Another software change has the read-only system open.
admin-system-busy = Hay otro cambio de software en curso. Inténtalo de nuevo cuando termine.

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = No se cambió nada, porque Trindle no pudo desbloquear el sistema: { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle no pudo volver a bloquear el sistema. Se bloquea en el próximo arranque: { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle no pudo mantener /usr/local con permiso de escritura: { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = Solo root puede ejecutarlo, y no mediante pkexec.

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Necesita Btrfs.

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = La instantánea está en su sitio y el equipo arranca desde ella. Trindle no pudo terminar de limpiar el sistema antiguo y lo intenta de nuevo en el próximo arranque: { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = Como máximo puede haber { $most } puertos abiertos.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle no pudo guardar la lista de puertos abiertos: { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = El cortafuegos sigue activado: { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = El complemento ahora pide otros puertos de red distintos de los permitidos. Vuelve a permitirlo para abrirlos.

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = Un programa solo se puede añadir para la persona que lo pide.

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = Otra restauración usó el mismo nombre hace un momento. Espera unos segundos e inténtalo de nuevo.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle no pudo desconectar { $path }: { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
        [one] 1 carpeta compartida no respondió, así que sigue conectada. Se desconecta cuando el equipo se apaga.
       *[other] { $n } carpetas compartidas no respondieron, así que siguen conectadas. Se desconectan cuando el equipo se apaga.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle no pudo desactivar el archivo de intercambio { $path }: { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle no pudo volver a activar el archivo de intercambio { $path }: { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } no es un archivo de intercambio del sistema.

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle no usará el archivo de intercambio { $path }, porque otros podrían cambiar o leer { $why }.

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle no pudo encontrar dónde está ahora el archivo de intercambio. Puede que salir de la hibernación no funcione.

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = La hibernación vuelve a funcionar después de reiniciar.

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = El chip ya se está configurando. Espera a que termine.

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = Contraseña del disco incorrecta.

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = Demasiadas contraseñas incorrectas. Espera un minuto y vuelve a probar.

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = El chip desbloqueó el disco al arrancar. No hay nada que hacer.

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = El disco cambió desde el arranque. Reinicia y prueba otra vez.

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = No se encontró el chip de seguridad. Actívalo en la BIOS.

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = Falta clevis, la herramienta que configura el chip.

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = El disco no tiene espacio para otra clave.

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = No se configuró el chip. El disco se abre con su contraseña.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = Los archivos de arranque cambiaron fuera de una actualización, así que el chip no se configuró.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = Este arranque no usó los archivos de arranque actuales. Reinicia y vuelve a intentarlo.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = La BIOS carga un controlador o programa desde un disco antes de Trindle, así que el chip no se configuró. Desactívalo en la BIOS y reinicia.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = Este no es el arranque habitual de Trindle, así que el chip no se configuró. El disco sigue abriéndose con su contraseña.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = El arranque seguro está desactivado, así que el chip no se configuró. Actívalo en la BIOS y reinicia.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Las claves de Secure Boot cambiaron, así que el chip no se configuró.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = El chip ya no abre el disco, así que no se puede sustituir una contraseña olvidada.


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = El menú de arranque no se puede cambiar mientras el equipo funciona desde una instantánea. Reinícialo con normalidad primero.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = No hay un menú de arranque que Trindle pueda cambiar.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = El menú de arranque ya se está cambiando. Inténtalo de nuevo en un momento.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle no pudo guardar la elección del menú de arranque: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = Crear el menú de arranque tardó demasiado, así que se dejó como estaba.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle no pudo crear el menú de arranque: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = No se instaló, porque quitaría { $list }.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = Ese no es uno de los extras.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = No se quitó, porque también quitaría { $list }.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = No se pudo eliminar { $place }: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = La carpeta personal de { $name } no es suya, así que se dejaron los datos de Flatpak que contiene.

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = No se pudo abrir la carpeta personal de { $name }, así que se dejaron los datos de Flatpak que contiene: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = La copia del controlador Wi-Fi no está en el equipo.

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = No se instaló, porque { $path } podría haber sido modificado.

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = No se instaló, porque la copia del controlador Wi-Fi está dañada.

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = No se instaló, porque también necesitaría { $list } de internet.

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = La copia del controlador Wi-Fi es para otro núcleo de Linux. Conecta un cable, o un teléfono por USB, y abre Más.

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = El controlador Wi-Fi no se puede compilar para el kernel actual, así que se quitó de nuevo.

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = Con Secure Boot activado, el controlador solo funciona una vez instalado Trindle. Instala Trindle y luego instala allí el controlador.

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = Usa solo letras y números, hasta 64.

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = La clave del controlador no está en el equipo. Instala primero el controlador.

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = No hay memoria comprimida que Trindle pueda cambiar.

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = No se pudo activar la memoria comprimida: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = No se pudo desactivar la memoria comprimida: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = Una actualización de seguridad seguía instalándose tras { $seconds } segundos, así que el equipo se apagó sin esperar más.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Hay aplicaciones Flatpak abiertas: { $list }. Ciérrelas primero y después desactive Flatpak.

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = Estos paquetes no estaban en el equipo antes de instalar Flatpak y siguen ahí: { $list }.

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = No se pudo leer la lista de paquetes guardada de antes de instalar Flatpak, así que no se comprobó qué queda: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = hay una unidad o un recurso compartido montado dentro

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = No se actualizó nada. No se pudieron leer las fuentes de las actualizaciones.

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = El PIN debe tener de 6 a 12 dígitos.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } no puede iniciar sesión, así que Trindle no ha cambiado nada.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = No se pudo activar el inicio de sesión automático. Faltan los ajustes de la pantalla de inicio de sesión.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = El inicio de sesión automático ya está configurado de otro modo, así que Trindle no ha cambiado nada.

admin-cache-changed = Los archivos de { $path } cambiaron durante la copia, así que no se movió nada.
admin-cache-kept = Se conservó { $path }: no todo lo que contiene está en la carpeta nueva.
admin-cache-refused = { $path } se dejó como estaba: es un enlace, un punto de montaje o no es la carpeta propia de la persona.
admin-cache-failed = La caché de { $name } no se convirtió en subvolumen: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = PIN incorrecto.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = La contraseña nueva funciona. No se pudo quitar la anterior.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = Los archivos de arranque no coinciden con los paquetes instalados, así que no se reparó nada.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = La carpeta de arranque de reserva contiene el cargador de otro sistema, así que no se reparó nada.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = La BIOS arranca primero algo que no es Trindle, así que no se reparó nada.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = La BIOS carga un controlador o programa desde un disco antes que Trindle, así que no se reparó nada.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = Los archivos de arranque no se pueden reparar desde una instantánea. Reinicia con normalidad primero.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = Se requiere la contraseña de administrador para un equipo que no se ha usado antes.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = El dispositivo cambió desde que se mostró. No se vinculó nada.

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = Único teclado conectado. Conecta otro teclado primero.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = Pon primero el dispositivo en modo de vinculación. No se eliminó nada.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = No hay pantalla para mostrar el código de vinculación. No se eliminó nada.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = El Bluetooth está abierto a otros programas. No se vinculó nada.
