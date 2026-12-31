
# machine translated (Spanish), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = Permisos de { $app }

# Under the list of switches in the permission window when all start off.
store-ask-above-off = Aún no se permite nada

# SAFETY: needs a human review before it ships
# Tip of the button that turns every switch on.
store-ask-allow-all = Permitir todo

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = Conservar opciones
store-first-title = Permitido a { $app }
store-first-asks = Pregunta antes
store-first-may-record = Puede usarse
store-first-next = Desde la próxima apertura
store-first-close = Cerrar
store-mic-asks = ¿Permitir que { $app } use el micrófono?
store-mic-late = { $app } ha dejado de esperar. Una vez permitido, volver a intentarlo en { $app }.
store-mic-never = No permitir nunca
store-mic-allow = Permitir
store-mic-always = Permitir siempre
store-sandbox-did-not-open = { $app } no se abrió en su sandbox
store-sandbox-off-can = Con el sandbox desactivado, { $app } puede leer, cambiar y borrar todo lo de esta cuenta, y cambiar lo que se permite a otras aplicaciones.
store-sandbox-on-may-not = Con él activado, puede que { $app } no se abra.
store-sandbox-turn-off = ¿Desactivar el sandbox?
store-sandbox-flathub-can = Con todo lo que Flatpak puede permitir, { $app } puede leer, cambiar y borrar todo lo de esta cuenta, y cambiar lo que se permite a otras aplicaciones. No es lo mismo que no tener sandbox, y puede que no baste.
store-sandbox-flathub-may-not = Sin ello, puede que { $app } no se abra.
store-sandbox-flathub-allow = ¿Permitir todo lo que Flatpak puede permitir?
store-sandbox-from-flathub = { $app }, de Flathub
store-sandbox-no = No
store-sandbox-yes = Sí
store-sandbox-not-saved = No se guardó
store-sandbox-from-debian = { $package } { $version }, de Debian
store-sandbox-from-github = { $package } { $version }, de github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }, de un archivo
store-sandbox-from-image = { $file }, de un archivo
store-sandbox-where = Su sandbox se puede desactivar en Ajustes, Permisos.
store-sandbox-flathub-where = Se puede permitir más en Ajustes, Permisos.
store-boxed-not-there = { $app } no está en este equipo
store-boxed-not-there-package = Se desinstaló, pero quedó su lanzador.
store-boxed-not-there-file = Su archivo ya no existe: { $file }
store-boxed-did-not-open = { $app } no se abrió
store-boxed-part-missing = Falta algo que necesita.
store-boxed-older-off = Puede que { $app } necesite sus ventanas antiguas
store-boxed-older-off-where = Están desactivadas para esta aplicación en Ajustes, Permisos.
store-boxed-files-refused = { $n ->
        [one] { $app } no recibió { $n } archivo
       *[other] { $app } no recibió { $n } archivos
    }
store-boxed-files-refused-why = Los enlaces y los archivos del sistema nunca se le entregan.
store-boxed-no-bus = { $app } se abrió sin algunas partes
store-boxed-no-bus-why = Su ventana de archivos, el icono de la bandeja y las notificaciones no funcionarán.
store-boxed-launchers-left = No se añadieron a las aplicaciones, porque otro programa tiene el mismo nombre o no pueden funcionar en una caja: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } no pudo abrir un enlace
store-link-no-browser = No hay ningún navegador elegido. Se puede elegir en Ajustes, Aplicaciones predeterminadas.
store-link-no-mail = No hay ninguna aplicación de correo elegida. Se puede elegir en Ajustes, Aplicaciones predeterminadas.
store-link-no-app = Ninguna aplicación abre enlaces { $kind }.
store-link-not-started = { $opener } no se inició.
store-link-kind = Los enlaces de ese tipo no se abren desde un sandbox.
store-link-many = Demasiados enlaces a la vez.
store-link-asks = { $app } quiere abrir { $opener }
store-link-open = Abrir
