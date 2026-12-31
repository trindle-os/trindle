
# machine translated (Spanish), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = Instalar { $name }

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Bienvenida

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Disco

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Privacidad

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Contraseña

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Cuenta

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Listo

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Instalando

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Hecho

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Preparando

# Red line at the foot when the installer's helper could not be started.
installer-no-start = No se pudo iniciar el instalador: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = No se pudo leer el plan.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = No se pudo leer el plan: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = La instalación se detuvo. No se ha escrito nada más.

# Name of the round button at the foot that goes back a page.
installer-back = Atrás

# Name of the main button at the foot that goes to the next page.
installer-next = Siguiente

# SAFETY: needs a human review before it ships
# Name of the main button at the foot of the Ready page that starts the install.
installer-install = Instalar

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = Reiniciar ahora

# Beside the keyboard test box on the first page.
installer-try-keyboard = Probar el teclado

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Escribir para probar el teclado

# SAFETY: needs a human review before it ships
# Note beside Install after one press, when the second press writes beside another system.
installer-arm = Haz clic otra vez para instalar

# SAFETY: needs a human review before it ships
# Note beside Install after one press, when the second press erases a whole disk.
installer-arm-erase = Haz clic otra vez para borrar e instalar

# Note beside Next on the first page while no language is chosen.
installer-missing-language = Elige un idioma
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Elige el idioma de Trindle

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Elige un teclado

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Elige zona horaria

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Elige un disco

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Leyendo las unidades otra vez

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Escribe la misma contraseña del disco dos veces

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Escribe un nombre de inicio de sesión

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Escribe un nombre para el equipo

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Escribe la contraseña dos veces

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Elige anillo o barra

installer-flatpak-no-browser = No se instalará ningún navegador web

# Title of the first page.
installer-welcome-title = Te damos la bienvenida a { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Idioma
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Idioma de Trindle

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Teclado

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Hora

# Under a card's head while nothing has been chosen in its list.
installer-select = Seleccionar

# Title of the disk page.
installer-disks-title = Disco para { $name }

# Sentence under the title of the disk page.
installer-disks-help = Reemplaza todo lo que hay en el disco elegido, salvo que se elija instalar junto a lo que ya hay.

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle no encontró ningún disco con tamaño suficiente. Necesita 20 GB.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = Borrar todo el disco

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Compartir el disco con { $what }

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } se quedan para lo que hay ahora y { $mine } son para Trindle

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = Espacio libre

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } y { $last }

# Under a disk's name: what is on it.
installer-disk-has = Contiene { $list }

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = Contiene { $list }, cifrado

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = Contiene un sistema cifrado

# Under a disk's name: there is nothing on it.
installer-disk-empty = Vacío

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = Contiene archivos, pero ningún sistema que Trindle reconozca

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = Archivo de intercambio, { $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = Crear archivo de intercambio

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Instalar Flatpak

# The two answers to that card's question.
installer-flatpak-yes = Sí
installer-flatpak-no = No

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = El arranque seguro está activado, así que no se puede hibernar, pero un archivo de intercambio sigue ayudando cuando falta memoria. Solo se crea si el disco tiene espacio de sobra.

# Title of the page about encrypting the disk.
installer-privacy-title = Cifrado del disco

# Head of the card with the three choices.
installer-privacy-locked = Bloqueo del disco

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = No cifrar

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Cifrar, pedir contraseña al iniciar

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Cifrar, desbloquear con el chip TPM

# Head of the card about the TPM chip.
installer-privacy-about = Chip TPM

# In the card about the chip, on a computer that has one.
installer-privacy-chip = El equipo tiene un chip TPM. El primer arranque tras la instalación pide la contraseña una vez mientras se configura el chip. Después, el chip desbloquea el disco. Guarda la contraseña. Hace falta si se cambia el chip o el disco pasa a otro equipo.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = El equipo no tiene un chip TPM que Trindle pueda usar, así que la contraseña se pide en cada arranque.

# Title of the disk password page.
installer-disk-title = Contraseña del disco

# SAFETY: needs a human review before it ships
# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = Contraseña del disco

# Name of the round button that makes up a passphrase.
installer-disk-suggest = Sugerir frase de contraseña

# Label and name of the second box of a password, where it is typed again.
installer-same-again = Repetir contraseña

# SAFETY: needs a human review before it ships
# Red line under the password boxes when the two do not match.
installer-mismatch = Las dos contraseñas no coinciden.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = Copia en papel

# Words in that card.
installer-disk-write-down-text = Anota la contraseña en papel y guárdala en un lugar seguro, lejos del equipo. Sin ella, nadie podrá abrir el disco jamás. No hay forma de volver a entrar. Una frase de contraseña de cuatro palabras corrientes es fácil de escribir y difícil de adivinar.

# Title of the account page.
installer-you-title = Cuenta de usuario

# Head of the card with the name boxes.
installer-account = Nombres

# Label and name of the box for the person's name.
installer-your-name = Nombre completo

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = Juan Pérez
installer-user-name-example = juan
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = Nombre de inicio de sesión

# Label and name of the box for the computer's name.
installer-host-name = Nombre del equipo

# Head of the card with the password boxes.
installer-your-password = Contraseña

# Label and name of the first password box.
installer-password = Contraseña

# Label of the strength meter and the name a screen reader gives it.
installer-strength = Seguridad de la contraseña

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Escribe un nombre de inicio de sesión.

# Red line under the account boxes: a name is too long.
installer-name-too-long = Ese nombre es demasiado largo.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = Empieza con una letra a-z.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Usa solo a-z, 0-9, - y _.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = Ese nombre ya lo usa el sistema.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Ponle un nombre al equipo.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Usa solo letras, dígitos y -.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Se adivina al instante.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] Se adivina en unos { $n } minuto.
       *[other] Se adivina en unos { $n } minutos.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] Se adivina en unas { $n } hora.
       *[other] Se adivina en unas { $n } horas.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] Se adivina en unos { $n } día.
       *[other] Se adivina en unos { $n } días.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] Adivinarla llevaría unos { $n } año.
       *[other] Adivinarla llevaría unos { $n } años.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = Adivinarla llevaría más que toda la historia registrada.

# Title of the Ready page.
installer-ready-title = Listo para instalar

# Head of the card about security updates.
installer-ready-security = Actualizaciones de seguridad

# In the card about security updates.
installer-ready-security-text = { $name } instala cada día las correcciones de seguridad de Debian. Se desactiva en Ajustes, Acerca del equipo.
installer-ready-notice = Software libre y de código abierto bajo la GNU GPL versión 3, sin garantía.

# SAFETY: needs a human review before it ships
# Sentence under the title when a whole disk will be replaced.
installer-ready-replaced = Todo lo que hay en { $disk } se reemplazará.

# SAFETY: needs a human review before it ships
# Sentence under the title when the install goes beside what is there.
installer-ready-kept = Todo lo que hay en { $part } se conserva, pero haz antes una copia de seguridad. Un corte de luz mientras se reduce puede hacer perder archivos.

# Sentence under the title when no disk has been chosen.
installer-ready-none = Ningún disco elegido

# Name of a row in the list: the whole disk will be used.
installer-ready-whole = Todo { $disk }

# SAFETY: needs a human review before it ships
# Words of that row.
installer-ready-whole-text = Todo lo que contiene se reemplaza por { $name }.

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = Junto a { $part }

# Words of that row.
installer-ready-beside-text = { $part } se reduce a { $size }, y { $name } se instala en el espacio que queda libre.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = Ningún disco

# Words of that row.
installer-ready-no-disk-text = Elige un disco.

# SAFETY: needs a human review before it ships
# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = Sin cifrar

# SAFETY: needs a human review before it ships
# Words of that row.
installer-ready-plain-text = Cualquiera que saque el disco puede leerlo.

# SAFETY: needs a human review before it ships
# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = Cifrado

# Words of that row when a password is typed at each start.
installer-ready-locked-password = La contraseña se escribe en cada arranque.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = La contraseña se escribe una vez y después el chip TPM desbloquea el disco.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Más un archivo de intercambio de { $gb } GB.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Necesita un chip TPM que Trindle pueda usar.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = El equipo tiene un chip TPM, que puede desbloquear un disco cifrado.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = El equipo no tiene un chip TPM que Trindle pueda usar.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle en { $trindle }, teclado { $keyboard }, hora de { $zone }.

# Title of the page shown while the install runs.
installer-installing-title = Instalando { $name }

# Head of the card that holds the short tour.
installer-tour = Un recorrido breve

# Title of the last page.
installer-done-title = { $name } instalado

# Head of the card that repeats the warning about the disk password.
installer-done-keep = Contraseña del disco

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = El disco está cifrado. El primer arranque pide la contraseña del disco una vez mientras se configura el chip, y después el disco se abre solo. Anota la contraseña en papel y guárdala en un lugar seguro, lejos del equipo. Sin ella, nadie podrá abrir el disco jamás.

# In that card when the password is typed at each start.
installer-keep-password = El disco está cifrado. Si aún no está hecho, anota la contraseña del disco en papel y guárdala en un lugar seguro, lejos del equipo. Sin ella, nadie podrá abrir el disco jamás.

# Title of the first slide.
installer-slide-ring = Todo en un círculo
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Todo en un solo menú

# Words of the first slide.
installer-slide-ring-text = Mueve el puntero al borde de la pantalla y haz clic para abrir el anillo. Los programas están alrededor, y la hora y los interruptores en el centro.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Pulsa el botón del extremo izquierdo de la barra, o la tecla Super, para abrir el menú. Los programas están en el menú, con los controles deslizantes de sonido y brillo y los interruptores junto a ellos.

# Title of the second slide.
installer-slide-snapshots = Deshaz una mala actualización

# Words of the second slide.
installer-slide-snapshots-text = Trindle toma una instantánea del sistema antes y después de cada cambio de software. El sistema puede volver a cualquiera de ellas desde Ajustes, o desde el menú de arranque si el equipo no inicia.

# Title of the third slide.
installer-slide-apps = Aplicaciones que no estorban

# Words of the third slide.
installer-slide-apps-text = Aplicaciones de Flathub, las propias de Debian, AppImages y fuentes de software, todo en un solo lugar, con copias de seguridad que se pueden llevar a otro equipo.

# Title of the fourth slide.
installer-slide-yours = Personalizar

# Words of the fourth slide.
installer-slide-yours-text = Elige claro u oscuro, escoge sonidos y usa un portapapeles que recuerda lo copiado.

# Title of the fifth slide.
installer-slide-small = Pequeño y silencioso

# Words of the fifth slide.
installer-slide-small-text = El escritorio usa poca memoria y arranca en pocos segundos, así que un portátil antiguo vuelve a parecer nuevo.

# Title of the tour slide about the ring.
installer-tour-ring = El anillo es todo el escritorio

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Haz clic en el borde de la pantalla y se abre el anillo

# Note on the ring picture, at the time.
installer-tour-ring-time = La hora y la fecha, en el centro

# Note on the ring picture, at the programs.
installer-tour-ring-programs = Los programas están alrededor

# Note on the ring picture, at the switches.
installer-tour-ring-switches = Interruptores de sonido, pantalla, todas las aplicaciones, mantener activo y apagar

# Title of the tour slide about Settings.
installer-tour-settings = Ajustes, en palabras sencillas

# Note on the Settings picture, at Network.
installer-tour-settings-network = Conectar a una red Wi-Fi en Red

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Claro u oscuro, en cualquier momento

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Veinte colores, o escribe otro

# Title of the tour slide about Apps.
installer-tour-apps = Aplicaciones, para todo lo demás

# Note on the Apps picture, at the list.
installer-tour-apps-many = Miles de programas gratuitos, de Flathub y Debian

# Note on the Apps picture, at updates.
installer-tour-apps-updates = Actualizaciones para todo, incluido el propio Trindle

# Title of the tour slide about voice control.
installer-tour-voice = Hablar con el equipo

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = El control por voz está en Ajustes, luego Anillo
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = El control por voz está en Ajustes, luego Barra

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Pulsa Añadir control por voz una vez. La descarga ocupa unos 150 MB y tarda unos minutos

# Note on the voice picture, about what to say.
installer-tour-voice-say = Después toca el centro del anillo y di el nombre de una aplicación, “más alto” o “ajustes de Wi-Fi”
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Después mantén pulsado el botón del menú y di el nombre de una aplicación, “más alto” o “ajustes de Wi-Fi”

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = La voz se entiende en el equipo y nunca se envía a ningún otro sitio

# Title of the tour slide about snapshots.
installer-tour-snapshots = Vuelve a antes de un cambio

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle toma una instantánea antes de cada actualización

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = Si algo se rompe, vuelve atrás desde el menú de arranque

# Name of the picture of the ring, and the head of its card.
installer-live-caption = El anillo, con todo dentro
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = La barra, con su menú

# Head of the card with the three first things to do.
installer-live-begin = Primeros pasos

# Name of the first thing to do.
installer-live-open = Abrir el anillo
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Abrir el menú

# Name of the second thing to do.
installer-live-speak = Usar el control por voz

# Name of the third thing to do.
installer-live-tab = Todo en el anillo
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = Todo en el menú

# The choice of the dark look.
installer-live-dark = Oscuro

# The choice of the light look.
installer-live-light = Claro

# Name the screen reader gives to the choice between dark and light.
installer-live-look = Claro u oscuro

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = Echar un vistazo primero

# Name of the main button that opens the installer.
installer-live-install = Instalar { $name }

# Foot of the install page while room is made on the disk.
installer-step-room = Particionando el disco

# Foot of the install page while the disk is prepared.
installer-step-prepare = Preparando el disco

# Foot of the install page while a place is made beside another system.
installer-step-place = Creando particiones para Trindle

# Foot of the install page while the disk is looked at.
installer-step-check = Comprobando lo que ya hay en el disco

# Foot of the install page while another system is made smaller.
installer-step-smaller = Reduciendo el otro sistema

# Foot of the install page while the disk is encrypted.
installer-step-lock = Cifrando disco

# Foot of the install page while the TPM chip is set up.
installer-step-chip = Configurando el chip TPM

# Foot of the install page while the system is copied.
installer-step-copy = Copiando Trindle al disco

# Foot of the install page while settings are written.
installer-step-settings = Escribiendo los ajustes

# Foot of the install page while the person's account is made.
installer-step-account = Creando la cuenta

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Quitando los archivos que solo hacen falta en el USB

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Añadiendo Flatpak

# Foot of the install page while the start-up files are made.
installer-step-startup = Creando los archivos de inicio

# Foot of the install page while the boot menu is set up.
installer-step-boot = Configurando el menú de arranque

# Foot of the install page while snapshots are set up.
installer-step-snapshots = Configurando las instantáneas

# Foot of the install page at the very end.
installer-step-finishing = Terminando

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } no pudo iniciarse: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } no terminó. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = No se pudo escribir { $path }: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } no es un disco.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } no es un disco.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = No se eligió ningún disco.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Trindle no puede usar ese nombre de inicio de sesión.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Trindle no puede usar ese nombre de equipo.

# Red line at the foot: the language cannot be used.
installer-bad-language = Trindle no puede usar ese idioma.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Trindle no puede usar ese teclado.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Trindle no puede usar esa zona horaria.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = Ese nombre tiene un carácter que Trindle no puede usar.

# Red line at the foot: a password has a line break in it.
# SAFETY: needs a human review before it ships
installer-bad-password = Una contraseña no puede tener saltos de línea.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = La segunda parte del instalador debe ejecutarse como root.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = El disco no tiene una partición de arranque que compartir, así que Trindle no puede instalarse junto a lo que ya hay en él.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle no encontró la nueva partición.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = No se pudo leer el tamaño de { $part }.

# SAFETY: needs a human review before it ships
# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle no puede reducir particiones { $fs }.

# SAFETY: needs a human review before it ships
# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle no puede reducir una partición de un tipo desconocido.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = Hace falta una contraseña para cifrar el disco.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = Una contraseña de 4 a 12 dígitos se leería como el PIN.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = No se pudo copiar el sistema: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = No se pudo copiar el sistema. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = No hay sitio suficiente para un archivo de intercambio.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = El espacio es demasiado pequeño para un archivo de intercambio.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = No se pudo leer dónde está el archivo de intercambio en el disco.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = No se pudieron identificar las particiones nuevas.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = No se pudo fijar la zona horaria: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle no pudo instalar el menú de arranque.

# Name of that button after one press, when a second press goes ahead.
installer-sure = Confirmar instalación

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = Mira lo que está abierto, usa el portapapeles y muestra el escritorio con un botón

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } es la memoria USB desde la que se está ejecutando Trindle.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } está en uso. Cierra lo que lo esté usando y vuelve a elegirlo.

# Said beside how far the install has got, once it has started.
installer-started = Instalando

# The button that ends an install under way.
installer-halt = Detener

# Beside Stop after its first press.
installer-halt-sure = ¿Detener la instalación? El contenido anterior del disco ya se ha perdido.

# While an install is being stopped.
installer-halting = Deteniendo

# When Stop could not let go of the disk.
installer-halt-stuck = No se pudo liberar el disco. Reinicia el equipo para intentarlo de nuevo.

# The copy is done and the person is still answering.
installer-step-waiting = Copiado. Esperando respuestas.

installer-already-running = Ya hay otro instalador en marcha.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle necesita al menos 1 GB de memoria, y el equipo tiene menos.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = El cifrado del disco necesita arranque UEFI, que el equipo no usa.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = Windows en { $part } se hibernó o se apagó con el inicio rápido. Reducirla ahora podría hacer que pierda sus archivos. Inicia Windows, elige Reiniciar y vuelve a intentarlo.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle está instalado, pero no se pudieron configurar las instantáneas: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle está instalado, pero no pudo añadir las instantáneas al menú de arranque: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = No todo se configuró

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle no pudo crear una frase de contraseña. Escribe una.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } no es el disco que se mostró. Elige el disco otra vez.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = El firmware es de 32 bits, así que Trindle necesita el disco entero.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } no usa una tabla de particiones GPT, así que Trindle no se puede instalar junto a lo que ya hay en él.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = La partición de arranque del disco es demasiado pequeña para compartirla, así que Trindle no puede instalarse junto a lo que ya hay en él.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle está instalado, pero no pudo crear el archivo de intercambio: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindle no pudo identificar { $dev } después de prepararlo.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = Todo lo que hay en { $disk } se reemplazará ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } se detuvo antes de terminar: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = No se pudo configurar el chip TPM, así que el disco pide su contraseña cada vez que arranca el equipo.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle está instalado, pero la pantalla de la contraseña del disco puede usar un teclado estadounidense.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle está instalado, pero no pudo activar la pantalla de inicio de sesión: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle está instalado, pero no se pudo añadir Flatpak: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak está añadido, pero sus componentes se quedarán al desactivarlo: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle está instalado, pero todavía no recibirá sus propias actualizaciones: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle está instalado, pero las instantáneas diarias de la carpeta personal están desactivadas. Actívalas en Ajustes, Instantáneas.

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle está instalado, pero no pudo añadirse a la lista de arranque del equipo: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = No se pudo quitar del sistema nuevo la cuenta { $user } de la memoria USB.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Menor que la memoria del equipo, así que no puede hibernar.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB, suficiente para hibernar

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = Tamaño del archivo de intercambio

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Se está instalando Trindle

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle no encontró ningún disco que pueda usar. Necesita 20 GB. Algunos portátiles ocultan el disco: pon el modo de almacenamiento de la BIOS en AHCI. Si tiene Windows, configura primero Windows para AHCI, o no arrancará.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = no se pueden leer los paquetes de Flatpak del lápiz USB

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle está instalado, pero la copia de Flatpak del lápiz USB sigue en el disco: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Cifrar, desbloquear con chip TPM y PIN

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = El equipo tiene un chip TPM. El primer arranque tras la instalación pide la contraseña una vez mientras se configura el chip. Después, el chip desbloquea el disco cuando se escribe el PIN, y se bloquea solo tras unos pocos PIN incorrectos. Guarda la contraseña. Hace falta si se olvida el PIN, se cambia el chip o el disco pasa a otro equipo.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = Repite el PIN

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = El PIN debe tener de 6 a 12 dígitos.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = Los dos PIN no coinciden.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Escribe el mismo PIN dos veces

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = Hace falta un PIN de 6 a 12 dígitos para el chip.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = La contraseña se escribe una vez y después el chip TPM desbloquea el disco con el PIN.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = El disco está cifrado. El primer arranque pide la contraseña del disco una vez mientras se configura el chip, y después el chip desbloquea el disco con el PIN. Anota la contraseña en papel y guárdala en un lugar seguro, lejos del equipo. Sin ella, nadie podrá abrir el disco jamás.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Con Flatpak.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Sin Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle beta
# Line under the beta heading.
installer-beta-line = Los comentarios son muy bienvenidos.
# Button in the beta note that opens the report window.
installer-beta-send = Informar de un problema o enviar comentarios
installer-privacy-chip-bios = Necesita arranque UEFI.
installer-privacy-chip-32 = Necesita arranque UEFI de 64 bits.
installer-chip-needs-64 = El chip TPM necesita arranque UEFI de 64 bits, que el equipo no tiene.
