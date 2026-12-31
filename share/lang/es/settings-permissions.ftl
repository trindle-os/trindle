
# machine translated (Spanish), not yet reviewed by a person.

# SAFETY: needs a human review before it ships
# Name of the Permissions page, in the page list and as its heading.
settings-permissions-title = Permisos

# Words people may search for to find the Permissions page, separated by spaces.
settings-permissions-keywords = permissions allow privacy flatpak flathub sandbox internet network files sound microphone camera bluetooth notifications plugins deb x11 xwayland older programs steam wine java screen terminal computer thunderbolt usb4 dock devices permisos permitir privacidad red archivos sonido micrófono cámara notificaciones complementos programas antiguos pantalla dispositivos

# Red words when a permission could not be changed and nothing more is known.
settings-permissions-not-changed = No se pudo cambiar el permiso. Inténtalo de nuevo.

# Words beside a plugin when its change was saved but the plugin could not be started again.
settings-permissions-plugin-not-restarted = Guardado, pero Trindle no pudo volver a iniciar el complemento. El cambio surte efecto la próxima vez que se inicie.

# Said beside an app, plugin or switch once a permission change is saved.
settings-permissions-saved = Guardado
settings-permissions-version-and-note = { $version }. { $note }
settings-permissions-next-opening = Guardado. Se aplica desde la próxima apertura.

# A permission's name and what is true with it off, one after another in a card's help text: { $title } is the permission, { $words } what it means.
settings-permissions-title-and-words = { $title }: { $words }

# Under the Allow older programs switch.
settings-permissions-older-why = Cada uno se ejecuta por separado. Si está desactivado, no se abren.

# Heading of the card with the switch for older programs.
settings-permissions-older = Programas antiguos

# Label and tip of the switch that lets older programs open.
settings-permissions-allow-older = Abrir programas antiguos

# Help text on the Thunderbolt and USB4 card when the ports only carry screens.
settings-permissions-lets-in-screens = Los puertos son solo para pantallas, así que ningún dispositivo puede acceder a la memoria del equipo. No hay nada que preguntar.

# Help text on the Thunderbolt and USB4 card when the ports only carry USB and screens.
settings-permissions-lets-in-usb = Los puertos son solo para USB y pantallas, así que ningún dispositivo puede acceder a la memoria del equipo. No hay nada que preguntar.

# Help text on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-lets-in-all = Los puertos dejan conectarse a cualquier dispositivo, así que no hay nada que preguntar. Lo decide el firmware del equipo.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry screens.
settings-permissions-short-screens = Solo las pantallas usan los puertos.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry USB and screens.
settings-permissions-short-usb = Solo USB y pantallas usan los puertos.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the firmware lets every device in.
settings-permissions-short-firmware = El firmware deja que todos los dispositivos se conecten.

# Under a package's name: its version number is { $v }.
settings-permissions-version = Versión { $v }

# Under a plugin's name when it asks for nothing: its version number is { $v }.
settings-permissions-version-asks-nothing = Versión { $v }. No pide nada.

# Under a plugin's name, with no full stop, since more may follow: its version number is { $v }, and { $notes } lists what it may do that matters most, such as "it can act as you and it can type into your windows".
settings-permissions-version-notes = Versión { $v }: { $notes }

# Under a plugin's name: the words so far are { $sub }, then the ports it listens on in { $detail }.
settings-permissions-sub-listen = { $sub }. { $detail }

# Red words when a Thunderbolt or USB4 device could not be forgotten.
settings-permissions-not-forgotten = No se pudo quitar el dispositivo. Inténtalo de nuevo.

# Heading of the Thunderbolt and USB4 card.
settings-permissions-thunder = Thunderbolt y USB4

# Help text of the Thunderbolt and USB4 card: { $about } is a further sentence, or nothing.
settings-permissions-thunder-about = Los dispositivos Thunderbolt y USB4 permitidos siempre se conectan sin preguntar. Quita un dispositivo para que se vuelva a preguntar. { $about }

# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-ports = Puertos

# Under The ports while the Thunderbolt and USB4 card is read.
settings-permissions-reading-ports = Comprobando los puertos…

# Heading of a line on the Thunderbolt and USB4 card.
settings-permissions-devices-allowed = Dispositivos permitidos

# Under a line of the Thunderbolt and USB4 card while it is read.
settings-permissions-reading = Cargando…

# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-memory-apart = Protección de la memoria

# Heading of the line on the Thunderbolt and USB4 card when the computer has no such ports.
settings-permissions-no-ports = No hay puertos Thunderbolt ni USB4

# Under Devices allowed when the computer has no Thunderbolt or USB4 ports.
settings-permissions-none-plug = Ningún dispositivo se conecta de esa forma.

# Heading of the line on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-nothing-ask = Nada que preguntar

# Under Devices allowed when the ports let every device in themselves.
settings-permissions-every-one = Todos. Lo deciden los puertos.

# Help text of the Thunderbolt and USB4 card when the computer keeps devices away from memory.
settings-permissions-iommu = El equipo también impide que los dispositivos accedan a otra memoria, así que el riesgo es menor. Un dispositivo quitado sigue conectado hasta desenchufarlo.

# Help text of the Thunderbolt and USB4 card when the computer does not keep devices away from memory.
settings-permissions-no-iommu = Un dispositivo quitado sigue conectado hasta desenchufarlo. Al volver a enchufarlo, se pregunta de nuevo.

# Heading of the line on the Thunderbolt and USB4 card that lists the devices.
settings-permissions-asked-before = Pregunta por dispositivos nuevos

# Red words when the list of allowed Thunderbolt devices could not be read: the reason is { $why }.
settings-permissions-devices-not-read = Trindle no pudo leer la lista de dispositivos permitidos: { $why }

# Shown when no Thunderbolt or USB4 device has been allowed always.
settings-permissions-no-device = Aún no hay dispositivos permitidos

# Tip of the button that forgets an allowed Thunderbolt or USB4 device.
settings-permissions-forget-device = Quitar dispositivo

# Name given to a Thunderbolt or USB4 device that has none.
settings-permissions-a-device = Un dispositivo Thunderbolt

# SAFETY: needs a human review before it ships
# Under an allowed device's name when its maker is not known.
settings-permissions-may-always = Puede conectarse siempre

# SAFETY: needs a human review before it ships
# Under an allowed device's name: the maker is { $vendor }.
settings-permissions-made-by = Fabricado por { $vendor }. Puede conectarse siempre.

# Headline while the list of apps is being read.
settings-permissions-reading-apps = Comprobando lo que pueden usar las aplicaciones…

# Headline while Flatpak is still answering: how many apps are listed.
settings-permissions-reading-each =
    { $n ->
        [one] Comprobando lo que puede usar { $n } aplicación…
       *[other] Comprobando lo que pueden usar { $n } aplicaciones…
    }

# Headline when no app or plugin is kept in a box of its own.
settings-permissions-no-apps = Ninguna aplicación ni complemento en su propia caja

# Headline when exactly one app is kept in a box of its own.
settings-permissions-one-app = Una aplicación se ejecuta en su propia caja y solo puede usar lo que permite Permisos.

# Headline: how many apps and plugins are kept in a box of their own.
settings-permissions-many-apps =
    { $n ->
        [one] { $n } aplicación o complemento se ejecuta en su propia caja y solo puede usar lo que permite Permisos.
       *[other] { $n } aplicaciones y complementos se ejecutan cada uno en su propia caja y solo pueden usar lo que permite Permisos.
    }

# Heading of the card for apps from Flathub.
settings-permissions-flathub-apps = Aplicaciones de Flathub

# Heading of the card for programs installed in their own folder.
settings-permissions-own-folder = En su propia carpeta

# Heading of the card for plugins.
settings-permissions-plugins = Complementos

# Heading of the card for AppImages.
settings-permissions-appimages = AppImages

# Heading of the card for programs started from Folders.
settings-permissions-from-folders = Iniciados desde Folders

settings-permissions-other = Otros ajustes

# Under a kind of app on the Permissions page when none is installed.
settings-permissions-none-installed = Ninguno instalado

# Under a kind of app on the Permissions page when none has been run.
settings-permissions-none-run = Ninguno todavía

# Help text of the Plugins card (the information button).
settings-permissions-plugins-about = Los complementos empiezan con límites, y solo se puede permitir lo que un complemento pide. Un complemento en segundo plano se reinicia enseguida tras un cambio.

# Typing codes card: every short code Trindle swaps for words as words are typed.
settings-permissions-codes = Códigos de escritura

settings-permissions-codes-about = Códigos cortos que Trindle cambia por palabras al escribir. Cada uno muestra el complemento del que procede.

settings-permissions-codes-none = No hay códigos activos

# Button on a plugin's row: stops that plugin's codes.
# SAFETY: needs a human review before it ships
settings-permissions-codes-off = Desactivar los códigos de { $name }

settings-permissions-codes-count =
    { $n ->
        [one] Un código, { $id }
       *[other] { $n } códigos, { $id }
    }

# A code's second line: what it types and who owns it.
settings-permissions-code-types = Escribe «{ $words }» para { $name }

settings-permissions-codes-more =
    { $n ->
        [one] Hay un código más activo
       *[other] Hay { $n } códigos más activos
    }

# Line on the typing codes card when the plugins folder could not be read: the list may be missing codes.
# SAFETY: needs a human review before it ships
settings-permissions-codes-unread-line = No se pudo leer la carpeta de complementos

# Red words under that line.
# SAFETY: needs a human review before it ships
settings-permissions-codes-unread = Trindle no pudo leer la carpeta de complementos, así que pueden faltar algunos códigos.

settings-permissions-kind-tip = Tipo de aplicación

# Heading of the card for programs that are not in a box.
settings-outside-heading = Fuera de una caja

# Help text of that card (the information button): what Trindle can and cannot do for them.
settings-outside-about = Trindle comprueba cada pocos segundos e informa de lo que encuentra. No puede detener estos programas, y puede que se le escape uno que solo se ejecuta un momento. Los programas en una caja solo pueden usar lo que la caja permite.

# Label of the switch for the notice about the network.
settings-outside-network = Avisar del uso de la red

# Label of the switch for the notice about the person's files.
settings-outside-files = Avisar del acceso a archivos

# Tip of the round button that makes a program be said again; { $name } is the program.
settings-outside-forget = Quitar { $name }

# Under a program marked fine for the network.
settings-outside-fine-network = Usar la red no se notifica.

# Under a program marked fine for the person's files.
settings-outside-fine-files = Tener archivos abiertos no se notifica.

# The line in the card when no program is marked fine.
settings-outside-no-fine = Ningún programa ignorado

# Heading of the card for downloaded files.
settings-downloads-heading = Archivos descargados

# Help text of that card (the information button).
settings-downloads-about = Los archivos de Descargas, y los que el navegador ha marcado como descargados, se abren en una caja. El programa que abre uno recibe solo ese archivo, de solo lectura, sin internet ni carpetas. No cubre el botón Abrir propio de un navegador, ya que inicia el programa por su cuenta.

# Label of the switch that opens downloaded files in a box.
settings-downloads-box = Abrir en una caja

# Tip of the switch that opens one type of downloaded file as normal; { $kind } is the type, such as pdf.
settings-downloads-normal = Abrir los archivos { $kind } de forma normal

# Name of a file type in the list; { $kind } is the ending, such as pdf.
settings-downloads-type = Archivos { $kind }

# The line in the card when no downloaded file has been opened in a box yet.
settings-downloads-none = Aún no hay tipos de archivo

# Behind the i beside a box's folders switch (AppImages and programs started from Folders); "this" and "it" are that switch.
settings-permissions-files-off-about = Con esto desactivado, la aplicación solo recibe el archivo abierto con ella. Para guardar en cualquier otro sitio, tiene que estar activado.
