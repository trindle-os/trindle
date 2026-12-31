
# machine translated (Spanish), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Instantáneas

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = instantáneas instantánea snapshots snapshot restaurar deshacer revertir volver atrás copia de seguridad actualización se rompió btrfs snapper menú de arranque grub versiones anteriores versión antigua archivo eliminado recuperar inicio copias carpeta personal diaria ocultos archivos con punto

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = Trindle no hizo la instantánea porque el disco está casi lleno.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = hoy a las { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = ayer a las { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = el { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = No se pudo reiniciar el equipo. Reinícialo desde el anillo.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = No se pudo reiniciar el equipo. Reinícialo desde la barra.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = Haciendo una instantánea

# Said beside the set aside line while the space is freed.
settings-snap-freeing = Liberando…

# Said beside the set aside line once the space is freed.
settings-snap-freed = Liberado

# SAFETY: needs a human review before it ships
# Said beside a snapshot while it is restored.
settings-snap-restoring = Restaurando

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = Tras el próximo reinicio, el sistema vuelve a la instantánea { $n }. Los cambios desde entonces se apartan, no se pierden.

# SAFETY: needs a human review before it ships
# Said beside a snapshot while it is deleted.
settings-snap-deleting = Eliminando

# SAFETY: needs a human review before it ships
# Said beside a snapshot once it is deleted.
settings-snap-deleted = Eliminada

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = Esperando la contraseña…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = Se hace una instantánea cada día

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = No se hacen más instantáneas

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Conservada

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = Eliminando

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = Eliminado

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] Aún no hay instantáneas
        [one] Una instantánea
       *[other] { $n } instantáneas
        [many] { $n } instantáneas
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = La primera se hace en menos de un día.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = Ocupan { $size }, medido { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Eliminar todo

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Instantáneas de la carpeta personal

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Hace una instantánea al día de toda la carpeta personal de cada persona del equipo, incluidas las carpetas ocultas como .config. Cada instantánea se conserva los días elegidos y después se elimina. Folders puede recuperar una versión anterior de cualquier archivo, o uno eliminado por error: haz clic derecho en él y elige Versiones anteriores. Cada persona solo ve lo que podía ver ese día, así que las carpetas personales privadas siguen siendo privadas. Un archivo que otros podían abrir sigue abierto para ellos en esa instantánea hasta que se elimina. No se incluye una carpeta personal que esté en un disco propio. Estas instantáneas son aparte de las del sistema. Usan espacio en el disco: un archivo eliminado o cambiado ocupa espacio hasta que se elimina la última instantánea que lo contiene. Eliminarlas libera el espacio de inmediato para todos y no se puede deshacer. No se hace ninguna instantánea mientras el disco está casi lleno. Cambiar cualquier cosa aquí requiere la contraseña de un administrador.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Instantánea diaria de la carpeta personal

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Cada carpeta personal completa, también las carpetas ocultas, una vez al día. Se conserva { $time }.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Conservar instantáneas durante

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Tiempo de conservación

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Comprobando las instantáneas…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = No se pudieron leer las instantáneas.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = Arrancado desde la instantánea { $n }, así que no se conserva nada de lo que se haga ahora.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n } instantánea, hecha { $when }.
       *[other] { $n } instantáneas. La más reciente se hizo { $when }.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = Aún no hay instantáneas. Se hace una antes de cada cambio de software.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, conservada hasta que se elimine

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Restaurar instantánea

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Eliminar instantánea

# SAFETY: needs a human review before it ships
# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = Reiniciar ahora

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = Aún no están configuradas.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Las instantáneas no están configuradas. Reinstalar el paquete trindle las configura: sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = otro tipo

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Las instantáneas necesitan Btrfs. El sistema usa { $fs }.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Las instantáneas necesitan Btrfs. El sistema usa { $fs }. Elige Btrfs para el sistema al instalar Debian.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = No hay instantáneas

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = Sin instantáneas

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = Sin instantáneas

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Cargando…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = No se pudieron leer las instantáneas

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = Aún ninguna

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Hacer instantánea ahora

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Reinicia primero con normalidad.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] Un sistema antiguo apartado tras una restauración
       *[other] { $n } sistemas antiguos apartados tras restauraciones
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Eliminar

# Heading of the card for taking a snapshot.
settings-snap-take-one = Nueva instantánea

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = Se arrancó desde la instantánea { $n }

# Under the Started from snapshot heading.
settings-snap-nothing-kept = Los cambios no se conservarán.

# Heading of a line on the Before restoring card.
settings-snap-files-too = Archivos personales en las instantáneas

# SAFETY: needs a human review before it ships
# Heading of the card about what to know before restoring.
settings-snap-before = Antes de restaurar

# Help text of the Before restoring card (the information button).
settings-snap-before-about = Arrancado desde una instantánea, así que no se conserva nada de lo que se haga ahora. Para dejar el sistema así, pulsa Restaurar instantánea junto a ella en la lista y luego reinicia. La carpeta personal puede formar parte del sistema. Si es así, restaurar también devuelve los archivos personales a como estaban, así que antes copia todo lo nuevo a un lugar seguro.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = Archivos del sistema bloqueados

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Bloqueados

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Desbloqueados
