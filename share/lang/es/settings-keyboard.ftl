# machine translated (Spanish), not yet reviewed by a person.

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = Teclado y ratón

# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = distribución idioma escritura bloq mayús teclado en pantalla botón anillo ratón panel táctil touchpad puntero velocidad tocar clic desplazamiento rueda más lento más rápido natural zurdo complemento atajo teclas reasignar cambiar intercambiar ctrl escape super alt mac botones laterales pulsado mantenido creado por programas keyd

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = Escribiendo en { $layout }.

# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = Alt y Mayús cambian a { $layout }.

# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Bloq Mayús no hace nada.

# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Bloq Mayús funciona como { $key }.

# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = otra tecla Ctrl

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Retroceso

# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = Falta la lista de distribuciones de teclado.

# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = Teclado

# Heading of the line in that card.
settings-keyboard-no-list-heading = La lista de distribuciones de teclado no está disponible

# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = Para instalarla, ejecuta: sudo apt install xkb-data

# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
        [one] Hay una tecla o un botón cambiado.
       *[other] Hay { $n } teclas y botones cambiados.
    }

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = Distribución

# Heading of the layout line, and the name of its list.
settings-keyboard-layout = Distribución

# Heading of the variant line, and the name of its list.
settings-keyboard-variant = Variante

# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = Estándar

# First choice in the list of second layouts: no second layout.
settings-keyboard-none = Ninguna

# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = Cambiar a

# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = En uso ahora

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Bloq Mayús

# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = Otra tecla Ctrl

# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape

# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Retroceso

# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = Nada

# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = Tecla Bloq Mayús

# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = Botón de teclado del anillo
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = Botón de teclado de la barra

# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = Otras teclas

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = Un programa no puede cambiarlo.

# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = Pulsa la tecla o el botón del ratón que quieras cambiar.

# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = No se pulsó ninguna tecla, así que no se añadió nada.

# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = Escribe la tecla que se usará en su lugar, por ejemplo Escape o Ctrl+C, o escribe Nada.

# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = Trindle no pudo saber qué tecla era. Elige la tecla de la lista.

# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = Todos los teclados y ratones

# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = Anulado por un cambio de abajo

# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = Cambiar { $key } en

# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = Cambiar { $key } por

# Name of the bin button that takes a change away.
settings-keyboard-take-away = Quitar cambio

# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = Se ignoró la línea { $n }: { $why }

# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = No se pudieron leer las teclas cambiadas

# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = Las teclas funcionan con normalidad hasta que Trindle pueda leer los cambios. { $why }

# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = Tecla o botón

# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = Pulsar una tecla o un botón

# Heading of the line for changing a key or button.
settings-keyboard-keys-add = Cambiar una tecla

# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = { $key } ya se ha cambiado.

# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = Teclas y botones

# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = Cualquier tecla o botón del ratón puede hacer otra cosa. Puede convertirse en otra tecla u otro botón, en teclas pulsadas juntas como Ctrl+C, o en teclas pulsadas una tras otra como H, I. También puede no hacer nada, o hacer una cosa al pulsar y otra al mantener, por ejemplo Escape al pulsar y Ctrl al mantener. Funciona en todas partes, desde la pantalla de inicio de sesión. Ctrl, Alt y una tecla F siempre abren una consola de texto, y escribir allí trindle-settings --keys default devuelve todas las teclas a su estado original.

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = Intercambiar Ctrl y Bloq Mayús

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Bloq Mayús: pulsar para Escape, mantener para Ctrl

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = Intercambiar Escape y Bloq Mayús

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = Intercambiar Alt y Super, como en un teclado de Mac

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = Los botones laterales del ratón copian y pegan

# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
settings-keyboard-made-switch = Confiar en { $name }

# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = Ninguno por ahora

# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = Dispositivos creados por programas

# Words behind the i of that card.
settings-keyboard-made-about = Las herramientas de reasignación y los lanzadores de juegos pueden crear su propio teclado o ratón. Sus teclas y clics pueden escribir y jugar, pero no pueden pulsar botones protegidos, como Apagar o Permitir, ni responder a una pregunta dirigida a la persona que está ante el equipo. Activa uno para que también pueda pulsar botones protegidos. Las preguntas que piden una contraseña o el sí de un teléfono siguen aceptando solo el teclado, el ratón o el panel táctil del propio equipo, con cable o por Bluetooth.

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = Mando { $vendor }:{ $product }

# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $name } en { $title }

# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = Acciones de { $title }

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = Intercambiar A y B

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = Intercambiar X e Y

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = Invertir joystick derecho

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = Atajos de complementos

# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } no se usa: { $why }

# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = Teclas para { $label }

# Title of the mouse card.
settings-keyboard-mouse-title = Ratón

# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = Velocidad del puntero

# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = Velocidad de desplazamiento

# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = Desplazamiento natural

# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = Para zurdos

# Heading and switch name for the clicking helper.
settings-keyboard-clicker = Ayuda para hacer clic

# Title of the touchpad card.
settings-keyboard-touchpad-title = Panel táctil

# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = Tocar para hacer clic
settings-keyboard-tap-drag = Arrastrar tras un toque

# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = Desactivar al escribir

# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = Más lento

# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = Normal

# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = Más rápido

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = Puertos USB

# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } Trindle tampoco pudo deshacer el cambio: { $undo }
settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = Menos
settings-keyboard-key-equals = Igual
settings-keyboard-key-backspace = Retroceso
settings-keyboard-key-tab = Tabulador
settings-keyboard-key-left-bracket = Corchete izquierdo
settings-keyboard-key-right-bracket = Corchete derecho
settings-keyboard-key-enter = Intro
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = Punto y coma
settings-keyboard-key-apostrophe = Apóstrofo
settings-keyboard-key-grave = Acento grave
settings-keyboard-key-shift = Mayús
settings-keyboard-key-backslash = Barra invertida
settings-keyboard-key-comma = Coma
settings-keyboard-key-full-stop = Punto
settings-keyboard-key-slash = Barra
settings-keyboard-key-right-shift = Mayús derecha
settings-keyboard-key-keypad-star = Asterisco numérico
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = Espacio
settings-keyboard-key-caps-lock = Bloq Mayús
settings-keyboard-key-num-lock = Bloq Num
settings-keyboard-key-scroll-lock = Bloq Despl
settings-keyboard-key-keypad-minus = Menos numérico
settings-keyboard-key-keypad-plus = Más numérico
settings-keyboard-key-keypad-full-stop = Punto numérico
settings-keyboard-key-extra-backslash = Barra invertida extra
settings-keyboard-key-keypad-enter = Intro numérico
settings-keyboard-key-right-ctrl = Ctrl derecha
settings-keyboard-key-keypad-slash = Barra numérica
settings-keyboard-key-print-screen = Impr Pant
settings-keyboard-key-right-alt = Alt derecha
settings-keyboard-key-home = Inicio
settings-keyboard-key-up = Flecha arriba
settings-keyboard-key-page-up = Re Pág
settings-keyboard-key-left = Flecha izquierda
settings-keyboard-key-right = Flecha derecha
settings-keyboard-key-end = Fin
settings-keyboard-key-down = Flecha abajo
settings-keyboard-key-page-down = Av Pág
settings-keyboard-key-insert = Insert
settings-keyboard-key-delete = Supr
settings-keyboard-key-mute = Silenciar
settings-keyboard-key-volume-down = Bajar volumen
settings-keyboard-key-volume-up = Subir volumen
settings-keyboard-key-power = Encendido
settings-keyboard-key-keypad-equals = Igual numérico
settings-keyboard-key-pause = Pausa
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = Super derecha
settings-keyboard-key-menu = Menú
settings-keyboard-key-stop = Detener
settings-keyboard-key-undo = Deshacer
settings-keyboard-key-copy = Copiar
settings-keyboard-key-paste = Pegar
settings-keyboard-key-find = Buscar
settings-keyboard-key-cut = Cortar
settings-keyboard-key-help = Ayuda
settings-keyboard-key-calculator = Calculadora
settings-keyboard-key-sleep = Suspender
settings-keyboard-key-mail = Correo
settings-keyboard-key-back = Atrás
settings-keyboard-key-forward = Adelante
settings-keyboard-key-next-track = Pista siguiente
settings-keyboard-key-play-pause = Reproducir o pausar
settings-keyboard-key-previous-track = Pista anterior
settings-keyboard-key-stop-playing = Detener reproducción
settings-keyboard-key-home-page = Página de inicio
settings-keyboard-key-brightness-down = Bajar brillo
settings-keyboard-key-brightness-up = Subir brillo
settings-keyboard-key-left-click = Clic izquierdo
settings-keyboard-key-right-click = Clic derecho
settings-keyboard-key-middle-click = Clic central
settings-keyboard-key-back-button = Botón Atrás
settings-keyboard-key-forward-button = Botón Adelante
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = { $digit } numérico
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = Botón { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = Tecla { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = { $tap } al pulsar, { $hold } al mantener
# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = Capturas de pantalla, informes y atajos

# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = Hacer una captura de pantalla

# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = Mostrar atajos

# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = Hacer una captura de pantalla ahora

# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = Mostrar la lista ahora

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = Reiniciar el escritorio

# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = Reiniciar el anillo y los programas auxiliares
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = Reiniciar la barra y los programas auxiliares

# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = Reiniciar todo

# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = Teclas para { $label }

# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = Reiniciar ahora, sin cerrar las ventanas

# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = Preguntar y reiniciar todo

# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = Reiniciado

# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = Otro atajo ya usa { $keys }.

# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = No se pudo guardar. { $why }

# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = Informar de un problema o enviar comentarios

# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = Informar de un problema o enviar comentarios ahora

# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = No se pudo guardar el cambio porque no se pudieron leer las teclas cambiadas. No se cambió nada.
