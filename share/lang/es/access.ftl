## What an app can be allowed to do. Each permission has a name (said after
## "asks for", as in "Weather asks for the internet and sound"), a title, and
## for some a warning.

access-network-name = internet
access-sound-name = sonido
access-microphone-name = el micrófono
access-camera-name = la cámara
access-sound-and-microphone-name = el sonido y el micrófono
access-files-name = las carpetas Documentos, Descargas, Imágenes, Música, Vídeos y Escritorio

access-home-name = todo lo de la carpeta personal, incluidos los archivos de ajustes ocultos
access-devices-name = la cámara y otros dispositivos conectados
access-bluetooth-name = dispositivos Bluetooth, como auriculares
access-notifications-name = notificaciones
access-background-name = iniciarse al iniciar sesión
access-screen-name = imágenes de la pantalla, lo que se copia y escribir como si fuera el teclado
access-x11-name = dibujar sus ventanas a la antigua, lo que le permite vigilar otras aplicaciones antiguas y lo que se escribe en ellas
access-computer-name = trabajar fuera de su caja, con todo lo que la cuenta puede alcanzar
access-control-name = control del teclado, el ratón y el portapapeles
access-capture-name = compartir el ratón y el teclado con otro equipo
access-copied-name = los archivos que se copian
access-summon-name = abrir el anillo sobre una ventana a pantalla completa, como si se pulsara la tecla
# Shown instead of access-summon-name when the desktop has the bar.
access-summon-name-bar = abrir el menú de la barra sobre una ventana a pantalla completa, como si se pulsara la tecla
access-listen-name = que otros equipos de la red local puedan acceder
access-home-network-name = solo dispositivos de la red local
access-usb-devices-name = escáneres y dispositivos USB
access-expand-name = expandir códigos cortos mientras se escriben
access-accessibility-name = leer todas las ventanas en voz alta
access-float-name = mantener un botón en la pantalla, por encima de las ventanas
access-type-name = escribir sus palabras en la ventana en uso y copiarlas, tras pulsar su botón o su atajo
access-selection-name = leer una vez el texto resaltado, justo después de pulsar su atajo o su botón
access-unnamed-name = algo sin nombre
access-flathub-everything-name = todo lo que Flatpak puede permitir
access-flathub-everything-warning = Con todo lo que Flatpak puede permitir, puede leer, cambiar y borrar todo lo de esta cuenta, y cambiar lo que se permite a otras aplicaciones. No es lo mismo que no tener sandbox.
access-sandbox-off-name = abrirse con el sandbox desactivado
access-sandbox-off-warning = Con el sandbox desactivado, puede leer, cambiar y borrar todo lo de esta cuenta, y cambiar lo que se permite a otras aplicaciones. Sus ajustes se guardan entonces en la carpeta personal, no en su sandbox.

access-control-warning = Escribe, hace clic y lee lo copiado como si la persona estuviera en el teclado. Solo permitir para un complemento de confianza.
# Said under control in the permission window for a plugin with a part that runs from login.
# SAFETY: needs a human review before it ships
access-control-background = Su parte en segundo plano puede mover el ratón y escribir en cualquier momento.
access-capture-warning = Mientras el puntero está en el otro equipo, todo lo que se escribe y se pulsa va al complemento. Solo permítelo para un complemento de confianza.
access-copied-warning = Lee exactamente los archivos que se copian mientras está permitido, y nada más. Solo permitir para un complemento de confianza.
access-summon-warning = Coloca el anillo, que recibe todo lo que se escribe, sobre un juego o una película sin que se toque ninguna tecla. Solo permitir para un complemento de confianza.
# Shown instead of access-summon-warning when the desktop has the bar.
access-summon-warning-bar = Coloca el menú de la barra, que recibe todo lo que se escribe, sobre un juego o una película sin que se toque ninguna tecla. Solo permitir para un complemento de confianza.
access-home-network-warning = Se comunica con todos los dispositivos de la red local, incluido el router, pero no con internet. Solo permitir para un complemento de confianza.
access-usb-devices-warning = Usa los escáneres y dispositivos de imagen conectados al iniciar, y ningún otro dispositivo USB. Solo permitir para un complemento de confianza.
access-expand-warning = Trindle vigila lo que se escribe para detectar los códigos del complemento y escribe sus palabras en su lugar. El complemento nunca ve lo que se escribe. Solo permítelo para un complemento de confianza.
access-accessibility-warning = Lee todo lo que hay en la pantalla. Como cualquier lector de pantalla, también pulsa botones y escribe texto en otras ventanas, aunque no tiene teclado ni ratón propios. Solo permitir para un complemento de confianza.
# SAFETY: needs a human review before it ships
access-type-warning = Durante diez minutos tras pulsar el botón o el atajo, escribe en la ventana en uso y reemplaza lo copiado. Lo escrito y lo copiado permanecen ocultos. Solo permitir para un complemento de confianza.
# SAFETY: needs a human review before it ships
access-selection-warning = Cada vez que se pulsa el botón o el atajo, lee una vez, en un máximo de cinco segundos, el texto resaltado en cualquier ventana, que puede ser privado. No puede modificarlo. Solo permitir para un complemento de confianza.

## Titles (for a tooltip) and the line under a switch, which says what switching it off means.
access-network-title = Internet
access-sound-title = Reproducir sonido
access-microphone-title = El micrófono
access-camera-title = La cámara
access-sound-and-microphone-title = Reproducir sonido y usar el micrófono
access-files-title = Las carpetas Documentos, Descargas, Imágenes, Música, Vídeos y Escritorio
access-home-title = Todo lo de la carpeta personal, incluidos los archivos de ajustes ocultos
access-devices-title = Cámara y otros dispositivos
access-bluetooth-title = Dispositivos Bluetooth
access-notifications-title = Mostrar notificaciones
access-background-title = Iniciarse al iniciar sesión
access-screen-title = Hacer capturas de la pantalla, leer lo que se copia y escribir como si fuera el teclado
access-x11-title = Dibujar sus ventanas a la antigua, lo que le permite vigilar otras aplicaciones antiguas y lo que se escribe en ellas
access-computer-title = Trabajar fuera de su caja, con todo lo que la cuenta puede alcanzar
access-sandbox-off-title = Abrirse con el sandbox desactivado
access-flathub-everything-title = Todo lo que Flatpak puede permitir
access-control-title = Controlar el teclado, el ratón y el portapapeles
access-capture-title = Compartir ratón y teclado
access-copied-title = Leer archivos copiados
access-summon-title = Abrir el anillo sobre una ventana a pantalla completa, como si se pulsara la tecla
# Shown instead of access-summon-title when the desktop has the bar.
access-summon-title-bar = Abrir el menú de la barra sobre una ventana a pantalla completa, como si se pulsara la tecla
access-listen-title = Accesible desde la red local
access-home-network-title = Acceder a la red local
access-usb-devices-title = Usar escáneres y dispositivos USB
access-expand-title = Expandir códigos cortos
access-accessibility-title = Leer ventanas en voz alta
# SAFETY: needs a human review before it ships
access-float-title = Mantener un botón en la pantalla
# SAFETY: needs a human review before it ships
access-type-title = Escribir palabras en la ventana en uso y copiarlas
# SAFETY: needs a human review before it ships
access-selection-title = Leer el texto resaltado
access-unnamed-title = Acceso sin nombre

## The few words on a plugin's row of the Permissions page.
access-note-acts-as-you = actúa como la persona en el teclado
access-note-home-network = llega a todos los dispositivos de la red local
access-note-usb-devices = usa escáneres y dispositivos de imagen
access-note-expand = escribe en ventanas
access-note-sandbox-off = Sandbox desactivado
access-note-flathub-everything = Todo lo que Flatpak puede permitir
access-note-selection = lee las palabras resaltadas
access-note-accessibility = lee todo lo que hay en la pantalla

access-listen-detail = { $ports }, solo desde equipos de la red local. También requiere acceso a internet.

## A request that is unusual for the kind of app that makes it.
access-unusual = Inusual en { $kind }. Permítelo solo si el origen de la aplicación es de confianza.
access-kind-terminal = una terminal
access-kind-calculator = una calculadora
access-kind-photo = una aplicación de fotos
access-kind-text-editor = un editor de texto
access-kind-browser = un navegador web
access-kind-office = una aplicación de ofimática
access-kind-graphics = una aplicación de gráficos
access-kind-game = un juego
access-kind-sound-video = una aplicación de sonido y vídeo
access-kind-programming = una herramienta de programación
access-kind-utility = una utilidad
access-kind-other = una aplicación así
