
# machine translated (Spanish), not yet reviewed by a person.

# How many apps there are, as part of a line under a page title.
store-grid-apps-count =
    { $n ->
        [one] { $count } aplicación
        [many] { $count } aplicaciones
       *[other] { $count } aplicaciones
    }

# How many updates wait, as part of the line under the front page's title.
store-grid-updates-waiting =
    { $n ->
        [one] { $count } actualización en espera
        [many] { $count } actualizaciones en espera
       *[other] { $count } actualizaciones en espera
    }

# Line under the title of the front page; says how many apps there are and what waits.
store-grid-home-line = { $apps } para elegir en Flathub; { $more }.

# Part of the front page's line when nothing waits to be updated.
store-grid-home-uptodate = todo está al día


# Line under the title of a search that found nothing.
store-grid-none-found = Ninguna aplicación coincide con «{ $text }»

# Line under the title of an empty page of apps.
store-grid-none-here = Aún no hay aplicaciones en la lista

# Under a page of apps: how many are shown of how many there are.
store-grid-showing = Mostrando { $shown } de { $apps }

# Link under a page of apps that shows more of them.
store-grid-show-more = Mostrar { $next } más

# Under the title of the page that waits for Flathub's list of apps.
store-wait-fetching = Obteniendo la lista de aplicaciones de Flathub. La primera vez tarda un minuto.

# Under the title of the waiting page when Flathub could not be reached though the computer is online.
store-wait-no-reach = Apps no pudo contactar con Flathub.

# Under the title of the waiting page when the computer is not connected.
store-wait-offline = Sin conexión a internet. La lista se vuelve a obtener cuando haya conexión.

# Main button of the waiting page that tries again to fetch Flathub's list.
store-wait-try-again = Reintentar

# Name of the way back from an app's page that was opened from the results of a search.
store-back-results = Resultados

# Red words under the search box when no web browser opens a link.
store-no-browser = No hay ningún navegador web para abrir { $url }. Instala uno desde Apps primero.

# Said in the card or under the title while the lists are being read.
store-looking = Buscando…

# Said under an app's row when it was taken off, and the word on its dial.
# SAFETY: needs a human review before it ships
store-done-removed = Eliminado

# The word on an app's dial when installing or removing did not work.
store-done-not = Falló

# The word on an app's dial when it was installed.
store-done-installed = Instalado

# Red words under an app when Flatpak gave no reason it would not work.
store-flatpak-refused = Flatpak falló.

# Tab of the Installed page that shows everything.
store-tab-all = Todas

# Tab of the Installed page that shows apps from Flatpak files.
store-tab-flatpak-files = Archivos Flatpak

# Tab of the Installed page that shows AppImages.
store-tab-appimages = AppImages

# Tab of the Installed page that shows programs from .deb files.
store-tab-deb-files = Archivos deb

# Tab of the Installed page that shows plugins.
store-tab-plugins = Complementos

# Line under the title of the Installed page when nothing is installed.
store-installed-nothing = Aún no hay nada instalado. Busca aplicaciones en Descubrir.

# Line under the title of the Installed page when only plugins are installed.
store-installed-only-plugins =
    { $n ->
        [one] 1 complemento instalado
        [many] { $n } complementos instalados
       *[other] { $n } complementos instalados
    }

# Start of the Installed page's line when programs are installed.
store-installed-programs =
    { $n ->
        [one] 1 programa instalado
        [many] { $n } programas instalados
       *[other] { $n } programas instalados
    }

# Start of the Installed page's line when plugins are installed with other things.
store-installed-things = { $n } elementos instalados

# Installed line when every program is from Flathub.
store-installed-all-flathub =
    { $n ->
        [one] { $start }, de Flathub
        [many] { $start }, todos de Flathub
       *[other] { $start }, todos de Flathub
    }

# Installed line when every program is from a Flatpak file.
store-installed-all-files =
    { $n ->
        [one] { $start }, de un archivo Flatpak
        [many] { $start }, todos de archivos Flatpak
       *[other] { $start }, todos de archivos Flatpak
    }

# Installed line when every program is an AppImage.
store-installed-all-appimages =
    { $n ->
        [one] { $start }, una AppImage
        [many] { $start }, todas AppImages
       *[other] { $start }, todas AppImages
    }

# Installed line when every program is from a .deb file.
store-installed-all-debs =
    { $n ->
        [one] { $start }, de un archivo .deb
        [many] { $start }, todos de archivos .deb
       *[other] { $start }, todos de archivos .deb
    }

# Installed line when programs come from several places; the places are listed after the comma.
store-installed-mixed-list = { $start }, { $parts }

# Installed line when plugins or .deb programs are among the apps; the kinds are listed after the colon.
store-installed-mixed-kinds = { $start }: { $parts }

# Part of the Installed line: how many apps are from Flathub.
store-installed-part-flathub = { $n } de Flathub

# Part of the Installed line: how many apps are from Flatpak files.
store-installed-part-files =
    { $n ->
        [one] 1 de un archivo Flatpak
        [many] { $n } de archivos Flatpak
       *[other] { $n } de archivos Flatpak
    }

# Part of the Installed line: how many AppImages there are.
store-installed-part-appimages =
    { $n ->
        [one] 1 AppImage
        [many] { $n } AppImages
       *[other] { $n } AppImages
    }

# Part of the Installed line: how many apps there are.
store-installed-part-apps =
    { $n ->
        [one] 1 aplicación
        [many] { $n } aplicaciones
       *[other] { $n } aplicaciones
    }

# Part of the Installed line: how many programs are from .deb files.
store-installed-part-debs =
    { $n ->
        [one] 1 de un archivo .deb
        [many] { $n } de archivos .deb
       *[other] { $n } de archivos .deb
    }

# Part of the Installed line: how many plugins there are.
store-installed-part-plugins =
    { $n ->
        [one] 1 complemento
        [many] { $n } complementos
       *[other] { $n } complementos
    }

# The whole Installed line: what is installed, then how up to date it is.
store-installed-line = { $said }. { $state }

# End of the Installed line when the one thing installed is up to date.
store-installed-state-one = Está al día.

# End of the Installed line when everything is up to date.
store-installed-state-all = Todos están al día.

# End of the Installed line when some have updates waiting.
store-installed-state-waiting =
    { $n ->
        [one] 1 tiene una actualización en espera.
        [many] { $n } tienen actualizaciones en espera.
       *[other] { $n } tienen actualizaciones en espera.
    }

# Line under the Installed title when the list is narrowed by a search, for programs.
store-installed-match-programs = { $shown } de { $total } programas coinciden con «{ $find }».

# The same when plugins are among the things.
store-installed-match-things = { $shown } de { $total } elementos coinciden con «{ $find }».

# Line under the Installed title while updates go in elsewhere: who is updating, then when the buttons come back.
store-installed-other-busy = { $who } { $back }

# Button at the top of the Installed page that adds an AppImage.
store-installed-add-appimage = Añadir AppImage

# Placeholder of the typing box on the Installed page.
store-installed-search = Buscar instaladas

# Line under the Installed title when an AppImage could not be added.
store-installed-appimage-failed = No se pudo añadir la AppImage.

# In the card of the Installed page when the search matches nothing.
store-installed-no-match = Nada de lo instalado coincide con «{ $find }».

# On an installed thing's line: its version.
store-installed-version = versión { $version }

# On an installed thing's line: its updates are held back.
store-installed-held = retenido

# On an installed thing's line: its updates are held back and a newer one waits.
store-installed-held-waits = retenido; { $waits }

# Tip and spoken name of the button while an app is updating.
store-installed-updating = Actualizando { $name }

# Tip and spoken name of the button that updates an app or plugin.
store-installed-update = Actualizar { $name }

# Tip of the round button that shows an installed app's page.
store-installed-about = Acerca de

# Under an installed thing's row while it is being taken off.
# SAFETY: needs a human review before it ships
store-installed-removing = Eliminando…

# Red words in the Installed card when the session bus cannot be asked for a file.
store-add-no-bus = Trindle no puede abrir el selector de archivos ahora mismo.

# Title of the window that asks which AppImage to add.
store-add-choose-title = Elegir AppImage

# Name of the filter in the window that asks which AppImage to add.
store-add-filter = AppImages

# Red words in the Installed card when the file chooser could not be asked.
store-add-no-chooser = Trindle no puede abrir el selector de archivos.

# Words in the Installed card while an AppImage is being added.
store-add-adding = Añadiendo…

# Words under the search box when an AppImage let go on the window is already there.
store-add-already = { $name } ya está instalada. Está en Instaladas.

# Words once an AppImage is in the ring.
store-add-in-ring = Añadida a la lista.

# Red words under the search box when a dropped file is not a Flatpak reference this computer can use.
store-add-bad-ref = Esa no es una referencia de Flatpak que el equipo pueda usar.

# Words under the search box once a Flatpak reference is installed.
store-add-installed-ref = { $name } instalado

# Red words when Flatpak gave no reason it would not install a reference.
store-add-ref-refused = Flatpak no pudo instalarlo.

# Red words under the search box when a Flatpak reference could not be installed; the reason follows.
store-add-ref-failed = Trindle no pudo instalar { $name }. { $why }

# Words in the Installed card while an AppImage replaces another.
store-add-replacing = Reemplazando…
# Red words under the search box when an AppImage is built for Intel or AMD and this computer is not.
store-add-intel = Creada para equipos Intel o AMD, no para este.
# Red words under the search box when an AppImage is built for ARM and this computer is not.
store-add-arm = Creada para equipos ARM, no para este.
# Red words under the search box when an AppImage is built for 32-bit computers.
store-add-32bit = Creada para equipos de 32 bits, no para este.
# Red words under the search box when an AppImage is built for some other kind of computer.
store-add-other-machine = Creada para otro tipo de equipo.
# Red words under the search box when a file is no AppImage program.
store-add-not-appimage = No es una AppImage.
store-add-link = Los enlaces no se abren. Elegir la propia AppImage.
store-add-unreadable = No se puede leer el archivo.

# Heading of the question when an AppImage has the name of one already there.
store-replace-head = { $name } ya está ahí

# Small heading over the AppImage being brought.
store-replace-new = La nueva

# Small heading over the AppImage already there.
store-replace-old = La existente

# Tip of the round button that keeps the AppImage already there.
store-replace-skip = Conservar la anterior

# Button that replaces the AppImage already there with the new one.
# SAFETY: needs a human review before it ships
store-replace-do = Reemplazar

# Red words under a button when a job ended and gave no reason.
store-job-no-reason = No terminó. No se dio ningún motivo.

# Tip of the round i button beside a refusal that shows what is behind it.
store-show-behind = Mostrar problema

# Note in the Search GitHub card when the computer has no internet.
store-gh-offline-note = Trindle no pudo buscar en GitHub sin conexión a internet.

# Note in the Search GitHub card while GitHub is being asked.
store-gh-asking = Consultando GitHub…

# Note in the Search GitHub card when GitHub knows nothing more.
store-gh-nothing-more = No hay nada más en GitHub.

# Note in the Search GitHub card while the projects found are looked through.
store-gh-looking =
    { $n ->
        [one] Buscando archivos AppImage y Flatpak en { $n } proyecto…
       *[other] Buscando archivos AppImage y Flatpak en { $n } proyectos…
    }

# Note in the Search GitHub card when no match has a file for this computer.
store-gh-none-fit = Ninguna de las coincidencias de GitHub tiene un archivo AppImage o Flatpak para el equipo.

# Heading of the card of matches from GitHub.
store-gh-on = En GitHub

# Heading of the card that holds the search box.
store-gh-search-card = Buscar en GitHub


# Line under the title of GitHub's results when the computer has no internet.
store-gh-offline = No se puede buscar en GitHub sin conexión a internet.

# On a GitHub project's line: it has a Flatpak file and an AppImage.
store-gh-both-kinds = Flatpak y AppImage

# Tip of the round button that shows or hides a project's files.
store-gh-see-files = Ver archivos

# Button that installs a GitHub project or file.
store-gh-install = Instalar

# Link to a project's page on GitHub.
store-gh-open = Abrir en GitHub

# Under a file of a GitHub project: its kind, its size and its release.
store-gh-file-line = { $kind }, { $size }, versión { $tag }

# Name of the GitHub key's button and of its box.
store-gh-key = Clave de GitHub

# Name of the GitHub key's button when a key is stored.
store-gh-key-stored = Hay una clave de GitHub guardada

# In the GitHub key's box: what the key is for.
store-gh-key-words = Casi seguro que no hace falta una clave. Sin clave, GitHub permite 60 solicitudes por hora desde el equipo. Con una, permite 5000. La clave se usa para ver archivos públicos y nada más, y no da a Trindle ninguna entrada a la cuenta de GitHub. Se guarda en el llavero y se envía solo a GitHub.

# Red words under the GitHub key's box when the key could not be removed.
store-gh-key-not-removed = No se eliminó: { $why }

# Red words under the GitHub key's box when the key could not be kept.
store-gh-key-not-kept = No se guardó: { $why }

# Placeholder of the GitHub key's box when a key is stored already.
store-gh-key-keep-empty = Déjalo vacío para conservarla

# Placeholder of the GitHub key's box.
store-gh-key-paste = Pegar clave

# Tip of the round button that removes the stored GitHub key.
store-gh-key-remove = Eliminar clave

# Link in the GitHub key's box to the page where a key is made.
store-gh-key-make = Crear clave en GitHub

# Tip of the round button that keeps the GitHub key typed.
store-gh-key-keep = Guardar clave

# Red words when a project's newest release has nothing for this computer.
store-gh-nothing-installs = Nada de su versión más reciente se puede instalar en el equipo.

# Word on the file's dial and under a GitHub file when it was added.
store-added = Añadido

# Heading of the card that makes a backup.
store-bk-card = Copia de seguridad

# Tip of the round button while the backup is being made.
store-bk-making-tip = Creando la copia de seguridad

# Main button that makes the backup.
store-bk-make = Crear copia de seguridad

# Tip of the round button that shows the backup in Folders.
store-bk-show = Abrir carpeta

# Name of the switch for the list of apps in a backup.
store-bk-apps = Aplicaciones

# Under the Apps switch: how many Flatpak apps are listed.
store-bk-apps-list =
    { $n ->
        [one] La lista de 1 aplicación Flatpak.
       *[other] La lista de { $n } aplicaciones Flatpak.
    }

# Under the Apps switch: the list, then why the file stays small.
store-bk-apps-sub = { $list }

# Name of the switch for the apps' own data in a backup.
store-bk-data = Datos propios de las aplicaciones

# Name of the switch for AppImages in a backup.
store-bk-appimages = AppImages

# Name of the switch for Trindle's settings in a backup.
store-bk-settings = Ajustes de Trindle

# Under a switch: what it holds, then how big it is now.
store-bk-now = { $sub } Ahora { $size }.

# Name of the row that says where the backup goes.
store-bk-where = Ubicación de la copia

# Under that row: the folder and the file's name.
store-bk-where-sub = La carpeta personal, como { $name }

# Heading of the card that puts a backup back.
store-bk-back-card = Restaurar copia de seguridad

# Tip of the round button, and name of the row, that choose a backup file.
store-bk-choose = Elegir archivo de copia de seguridad

# Note in the card that puts a backup back.
store-bk-back-note = Al restaurar se instalan las aplicaciones y se recuperan sus datos y ajustes. Los documentos y las imágenes no están en la copia, así que cópialos aparte.

# Said while a backup is being made.
store-bk-making = Haciendo la copia. Puede llevar unos minutos.

# Said when a backup is made: the file and its size.
store-bk-made = La copia es { $path } ({ $size }). Cópiala a una memoria USB o al almacenamiento en la nube para llevarla a otro sitio.

# Red words when no connection to the file chooser exists.
store-bk-no-bus = No se eligió ninguna copia de seguridad, porque Trindle no puede conectarse con el selector de archivos.

# Title of the window that asks which backup to use.
store-bk-choose-title = Elegir copia de seguridad

# Name of the filter in the window that asks which backup to use.
store-bk-filter = Copias de seguridad de Trindle y Flat

# Red words when the file chooser gave no answer.
store-bk-no-answer = No se eligió ninguna copia de seguridad, porque el selector de archivos no respondió.

# Said while a backup file is read.
store-bk-reading = Leyendo la copia de seguridad…

# Said when a backup was put back, after what was done; the first part is given.
store-bk-logout-after = { $last } Cierra la sesión y vuelve a iniciarla para ver todos los ajustes.

# Said once a Flat backup is read: how many apps and how many have settings.
store-bk-found =
    { $apps ->
        [one] Se encontró 1 aplicación, { $with } con ajustes. Empezando…
       *[other] Se encontraron { $apps } aplicaciones, { $with } con ajustes. Empezando…
    }

# Line under the title of the Software sources page: how many makers' sources are added.
store-src-line =
    { $n ->
        [0] Aún no se ha añadido ningún origen de software.
        [one] 1 origen de software añadido, al día con las actualizaciones de Debian.
       *[other] { $n } orígenes de software añadidos, al día con las actualizaciones de Debian.
    }

# Under a maker's source that is added and installed.
store-src-added = { $what } se añadió y se mantiene al día.

# Under a maker's source that is added but whose program is not installed.
store-src-no-program = { $what }. El origen está añadido, pero el programa no está instalado.

# Under a maker's source whose program is installed another way.
store-src-other-way = { $what }. Instalado de otra forma.

# Tip of the round button that removes a maker's source and its program.
store-src-remove-both = Eliminar con el origen

# Link to a maker's page, naming the program.
store-src-open = Abrir { $name }

# Tip of the round button that signs in to Tailscale.
store-src-tailscale-sign-in = Iniciar sesión en Tailscale

# Tip of the round button that adds a maker's source, naming the program.
store-src-add = Añadir { $name }

# Heading of the card of makers' sources that can be added.
store-src-ready = Listo para añadir

# Name of the field for the address of a source.
store-src-address = Dirección

# Name of the field for the suite of a source.
store-src-suite = Suite

# Name of the field for the components of a source.
store-src-components = Componentes

# Name of the field for a source's signing key.
store-src-key = Clave de firma

# Name of the field for the program to install from a source.
store-src-program = Programa que instalar

# Placeholder of the program field.
store-src-program-hint = Opcional

# Tip of the round button that adds the source typed.
store-src-add-this = Añadir origen

# Heading of the card that adds another source.
store-src-another = Añadir otro origen

# Note in that card.
store-src-another-note = Un origen puede instalar actualizaciones para todo el equipo, así que añade solo autores de confianza. Cada uno pide la contraseña de un administrador.

# Tip of the round button that removes a source that is already on the computer.
store-src-remove-this = Eliminar origen

# Heading of the card of sources already on the computer.
store-src-already = Ya en el equipo

# Red words when the addresses of a new source are not secure.
store-src-bad-address = Las dos direcciones deben empezar por https://

# Red words when the suite or components are not plain words.
store-src-bad-words = La suite y los componentes deben ser palabras simples.

# Red words when the program is not a package name.
store-src-bad-package = Ese no es un nombre de paquete.

# Word on a source's dial while its job starts.
store-src-starting = Iniciando

# Said under Tailscale's row while its sign-in page is opened.
store-src-opening = Abriendo la página de inicio de sesión de Tailscale…

# Said under Tailscale's row when it is connected.
store-src-connected = Conectado

# Said under the backup row when its apps come from an http address on the local network: the link is not encrypted, and the restore goes on.
store-bk-http-line = El enlace a las aplicaciones no está cifrado.

# Title of the card shown before a restore from an http address over the internet.
store-bk-http-title = Sin cifrar

# Words of that card.
store-bk-http-card = La conexión no está cifrada. Alguien podría ver lo que se envía por el camino, o cambiar la copia de seguridad por otra distinta.

# Label of the tick box on that card; the restore button works only once it is on.
store-bk-http-tick = Aceptar el riesgo

# Button on that card that restores the backup.
# SAFETY: needs a human review before it ships
store-bk-http-go = Restaurar

# Button on that card that gives the restore up.
# SAFETY: needs a human review before it ships
store-bk-http-cancel = Cancelar

# Heading of the card that asks what to do with a Flatpak being removed.
# SAFETY: needs a human review before it ships
store-flatpak-ask-head = ¿Desinstalar { $name }?

# Under that heading: how much saved data the app has.
store-flatpak-ask-size = Sus datos guardados ocupan { $size }.

# Under that heading when the app has saved no data.
store-flatpak-ask-none = No tiene datos guardados.

# Under that heading while the size of the saved data is being counted.
store-flatpak-ask-measuring = Midiendo sus datos guardados…

# Under the choices: the two that delete data cannot be undone.
# SAFETY: needs a human review before it ships
store-flatpak-ask-undone = Los datos borrados no se pueden recuperar.

# Button: remove the app and leave the data it saved.
# SAFETY: needs a human review before it ships
store-flatpak-keep = Desinstalar pero conservar los datos

# Button (red): remove the app and delete its saved data.
store-flatpak-wipe = Desinstalar con datos

# Button (red): delete only the saved data and keep the app.
store-flatpak-data-only = Borrar solo datos

# Why Delete its data only is greyed.
store-flatpak-data-only-none = No tiene datos guardados que borrar.

# Tip of the round button that shuts the card with nothing done.
# SAFETY: needs a human review before it ships
store-flatpak-cancel = Cancelar

# Said under the card or the row once only the data has been deleted.
store-flatpak-data-gone = Datos guardados borrados

# Words while only the data is being deleted.
store-flatpak-data-going = Borrando sus datos guardados…

# Under that heading when the folder of the saved data cannot be read, so its size is not known.
# SAFETY: needs a human review before it ships
store-flatpak-ask-uncounted = No se pudo medir el tamaño de sus datos guardados.

# Said before every Add of an AppImage from AppImageHub, in plain ink: what is and is not checked, and how Trindle boxes it.
store-hub-warning = AppImageHub solo enumera proyectos. Nadie los revisa ni los analiza, y no tienen por qué estar firmados. Trindle ejecuta cada AppImage en una caja con su propia carpeta personal privada. Al principio puede usar internet, el sonido y las carpetas Documentos, Descargas, Imágenes, Música, Vídeos y Escritorio. Todo ello se puede desactivar en Permisos.

# Said once where AppImages are listed: the line saying where each comes from is not checked.
store-from-hint = De dónde dice venir un AppImage es solo una guía. Trindle no lo comprueba.

# Where an AppImage comes from: a project on GitHub, by its owner and name.
store-from-github = En GitHub: { $repo }

# The same, with how many stars the project has.
store-from-github-stars =
    { $n ->
        [one] En GitHub: { $repo }, { $stars } estrella
       *[other] En GitHub: { $repo }, { $stars } estrellas
    }

# Where an AppImage comes from: a website, by its name.
store-from-site = No está en GitHub. Viene de { $site }

# Where an AppImage comes from, for one added by hand.
store-from-unknown = Origen desconocido

# Round button that opens the website an AppImage is fetched from.
store-from-site-open = Abrir sitio web

# When an app was last updated.
store-age-updated = Última actualización: { $date }

# The same, said in red, when that is more than six months ago.
store-age-updated-old = Última actualización: { $date }. No se actualiza desde hace más de seis meses, así que puede tener fallos de seguridad sin corregir.

# When the source does not say when an app was last updated.
store-age-updated-unknown = Última actualización: desconocida

# When an app's project was made.
store-age-created = Creado: { $date }

# When the source does not say when an app's project was made.
store-age-created-unknown = Creado: desconocido

# A date the source does not give, on a line of Facts.
store-age-not-known = Desconocido

# Title of the Browse AppImages page's first card, with the plain warning.
store-browse-about = Antes de añadir

# Title of the card that lists the AppImages.
store-browse-list = AppImages

# The same while AppImageHub's list is being fetched.
store-browse-fetching = Obteniendo la lista de AppImageHub…

# The same when the list could not be fetched.
store-browse-failed = Trindle no pudo obtener la lista de AppImageHub.

# The same with no internet and no copy kept.
store-browse-offline = No se puede obtener la lista de AppImageHub sin conexión a internet.

# In the list when the kind chosen has none.
store-browse-none = No hay AppImages en la lista

# Under the rows: how many are shown of how many.
store-browse-showing = Mostrando { $shown } de { $n }

# Round button that fetches an AppImage and adds it to Trindle's apps.
store-browse-add = Añadir a las aplicaciones

# Round button that asks GitHub for a project's dates, stars and files.
store-browse-details = Detalles y archivos

# Part of the front page's line when nothing is known to wait and looking for updates by itself is switched off in Settings.
store-grid-home-unchecked = la búsqueda de actualizaciones está desactivada

# One line at the foot of Apps' results when the search asks for ChatGPT, OpenAI or Codex.
store-chatgpt-returns = ChatGPT volverá cuando OpenAI firme su descarga.

# Line under the front page's title when it lists Flathub's apps and AppImageHub's; says how many there are and what waits.
store-grid-home-both = { $apps } para elegir en Flathub y AppImageHub; { $more }.

# Line under the front page's title when it lists only AppImageHub's apps.
store-grid-home-images = { $apps } para elegir en AppImageHub.

# The same: only Flatpaks.
store-show-flatpaks = Flatpaks

# The same: only AppImages.
store-show-appimages = AppImages

# Line under the name of an AppImage on a tile, with what it does.
store-appimage-line = AppImage: { $summary }

# The same when the list says nothing of what it does.
store-appimage-line-bare = AppImage

# Head of the card shown before any AppImage is installed.
store-appimage-warn-head = Los AppImages no se comprueban. Nadie los revisa ni los analiza.

# Under it: how Trindle boxes an AppImage.
store-appimage-warn-box = Trindle ejecuta cada AppImage en una caja con su propia carpeta personal privada. Al principio puede usar internet, el sonido y las carpetas Documentos, Descargas, Imágenes, Música, Vídeos y Escritorio. Todo ello se puede desactivar en Permisos.

# Label of the small tick in that card's corner; once it is set the card never comes again.
store-appimage-warn-hide = No volver a mostrar

# Button on that card that goes on with the install.
store-appimage-warn-ok = Continuar

# Button on that card that gives the install up.
store-appimage-warn-cancel = Cancelar

# Printed by the command line after a backup. { $size } is how big the file is.
store-cli-backed-up = copia de seguridad hecha ({ $size })

# Printed by the command line after Trindle's own settings were put back.
store-cli-settings-back = Se restauraron los ajustes de Trindle

# The row's name, its switch's name, and the ring's tooltip while it works.
store-flatpak-name = Flatpak

# Tooltip of the button, pressed twice, that removes Flatpak completely.
# SAFETY: needs a human review before it ships
store-flatpak-remove = Desinstalar Flatpak

# Red words under the row after the switch is pressed while Flatpak is on: what removing it deletes.
# SAFETY: needs a human review before it ships
store-flatpak-warning = Elimina Flatpak, todas las aplicaciones instaladas con él y los datos de esas aplicaciones, para todas las cuentas. No se puede deshacer.

# Red words under the row when the switch is pressed to turn Flatpak on with no internet connection.
store-flatpak-offline = Sin conexión a internet. Flatpak se instala desde internet.

# Red words under the Flatpak row when the switch is pressed to turn it off while a Flatpak app is open.
store-flatpak-apps-open = Hay aplicaciones Flatpak abiertas. Ciérrelas primero.

# Line under the front page's title when it lists Flathub's apps and Debian's own; says how many there are and what waits.
store-grid-home-flathub-debian = { $apps } para elegir en Flathub y en Debian; { $more }.

# Line under the front page's title when it lists AppImageHub's apps and Debian's own; says how many there are and what waits.
store-grid-home-images-debian = { $apps } para elegir en AppImageHub y en Debian; { $more }.

# Line under the front page's title when it lists Flathub's, AppImageHub's and Debian's apps; says how many there are and what waits.
store-grid-home-all = { $apps } para elegir en Flathub, AppImageHub y en Debian; { $more }.

# Line under the front page's title when it lists only Debian's own apps.
store-grid-home-debian = { $apps } para elegir en Debian.

# Line under the title when only Debian's apps are chosen and its list of them is not on this computer.
store-debian-no-list = La lista de aplicaciones de Debian aún no está en el equipo. Llega con la próxima búsqueda de actualizaciones.

# Selector by the title of Discover, a kind and results: every kind of app together.
store-show-all = Todas

# The same: only Debian's own apps.
store-show-debian = Debian

# Line under the name of one of Debian's own apps on a tile, with what it does.
store-debian-line = Debian: { $summary }

# Line under the name of a Flatpak on a tile of results, with what it does.
store-flatpak-line = Flatpak: { $summary }

# Said under results when one place searched did not answer, so the others' results still show.
store-source-failed = { $source } no respondió
store-source-fetching = Obteniendo resultados

# Tip of the round button that installs one of Debian's apps in a box of its own, with no password.
store-debian-install = Instalar { $name }

# Tip of the round button that takes one of Debian's apps out of its box, with everything it saved.
# SAFETY: needs a human review before it ships
store-debian-remove = Desinstalar { $name }

# Tip of the round button that takes off the computer one of Debian's apps that an older Trindle installed for everyone, after the administrator's password.
# SAFETY: needs a human review before it ships
store-debian-remove-all = Desinstalar { $name } para todos

# Red words under the search box when the app asked for is not in Debian's list of apps on this computer.
store-debian-not-listed = Esa aplicación no está en la lista de aplicaciones de Debian.

# Red words when Debian's lists have not been fetched to this computer, so no app can be installed from them.
store-debian-no-lists = La lista de aplicaciones de Debian aún no está en este equipo. Busca actualizaciones y vuelve a intentarlo.

# Red words when the computer could not reach Debian's servers to download an app.
store-debian-offline = No se pudo conectar con los servidores de Debian. Comprueba la conexión a internet y vuelve a intentarlo.

# Red words when apt's download of an app did not give a file. { $name } is the app's name.
store-debian-not-fetched = No se pudo descargar { $name } de Debian. Vuelve a intentarlo en unos minutos.
store-debian-large = { $name } es una descarga grande: { $size }. Instalar otra vez para descargarlo.


# Red words when the file that came for an app was not the size Debian's lists give. { $name } is the app's name.
store-debian-cut-short = La descarga de { $name } se interrumpió a medias. Vuelve a intentarlo.

# Red words when the file that came for an app was not that app's package. { $name } is the app's name.
store-debian-wrong-file = El archivo que llegó para { $name } no era el correcto, así que no se instaló nada.

# Red words when the disk has no room for an app and what it needs. { $name } is the app's name.
store-debian-disk-full = No hay suficiente espacio en el disco para { $name }. Libera espacio y vuelve a intentarlo.
store-too-many-installs = Solo pueden esperar instalación { $most } archivos a la vez.
