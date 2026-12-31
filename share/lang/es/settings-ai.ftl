
# machine translated (Spanish), not yet reviewed by a person.

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = Programas de IA

# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ia programas de ia claude codex cursor gemini aider agente valla sandbox aislamiento carpetas privadas compartir claves ssh token sudo

# Headline of the AI programs page.
settings-ai-note = La valla mantiene a los programas de IA lejos de los archivos personales. Por ejemplo, impide que un programa engañado reúna extractos bancarios y los envíe fuera. La protección tiene límites y no es una garantía. Algo podría pasar igualmente si un programa se empeña, si el software del equipo tiene un fallo, o si se aprueba una petición o se comparte una carpeta.

# Red words when a change to the fence could not be made.
settings-ai-not-changed = No se pudo cambiar el ajuste. Inténtalo de nuevo.

# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = Guardado

# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = Elegir carpeta para compartir

# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = No se pudo crear la clave. Inténtalo de nuevo.

# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = Solo los sitios de la lista

# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = Quitar sitio

# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com

# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = Añadir sitio

# Heading of the line for adding a site.
settings-ai-add-site = Añadir un sitio

# Heading of the card that limits the network of AI programs.
settings-ai-network = Red

# Help text of the Network card (the information button).
settings-ai-network-about = Si está desactivado, los programas de IA usan la red con normalidad. Si está activado, solo llegan a los sitios de abajo, por https, y la valla no tiene red propia. Las herramientas de un programa deben usar los ajustes de proxy que se les den. Añade el sitio del servicio de IA y el de cualquier origen de paquetes que necesite una instalación.

# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = Mantener dentro de la valla

# Under the fence switch when it is off.
settings-ai-fence-off = La valla está desactivada. Ahora los programas de IA pueden ver todo lo que ve el usuario.

# Heading of the card with the fence switch.
settings-ai-the-fence = La valla

# Help text of The fence card (the information button).
settings-ai-fence-about = Los programas de IA siguen pudiendo usar el sistema. En lugar de la carpeta personal, tienen una carpeta privada vacía, que se conserva entre ejecuciones. Solo aparecen en ella las carpetas compartidas. No pueden ver otros programas, la sesión, las claves ni las contraseñas. Un programa iniciado de otra forma, y no con un nombre de la lista, no queda dentro de la valla.

# Label of the switch that fences one AI program: its name is { $name }.
# SAFETY: needs a human review before it ships
settings-ai-fence-name = Poner { $name } dentro de la valla

# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = Quitar { $name }

# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = Usar carpeta existente para { $name }

# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = Usar carpeta existente

# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude

# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = Añadir un programa

# Help text of the AI programs card (the information button).
settings-ai-programs-about = Los programas se inician dentro de la valla. Si Usar carpeta existente está desactivado, el programa empieza con una carpeta privada nueva. Cada programa inicia sesión por su cuenta, dentro de la valla.

# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = No se comparte nada

# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = Solo lectura

# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = Quitar carpeta

# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = Solo lectura

# Tip of the button that shares a folder, and heading of its line.
# SAFETY: needs a human review before it ships
settings-ai-share-folder = Añadir carpeta

# Heading of the card listing folders shared with AI programs.
settings-ai-shared = Carpetas compartidas

# Help text of the shared folders card (the information button).
settings-ai-shared-about = Las demás carpetas de la carpeta personal siguen siendo privadas. Las carpetas ocultas y las que guardan claves, contraseñas o correo nunca se pueden compartir. Una carpeta compartida está disponible la próxima vez que se inicia el programa.

# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = Quitar equipo

# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local

# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = Añadir equipo

# Heading of the line for adding a computer.
settings-ai-add-computer = Añadir un equipo

# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = Pon la clave en cada equipo: { $key }

# Tip of the button that makes a key for AI programs.
# SAFETY: needs a human review before it ships
settings-ai-make-key = Crear la clave

# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = Crear una clave

# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = Equipos (ssh)

# Help text of the ssh card (the information button).
settings-ai-ssh-about = Dentro de la valla, ssh se conecta a través de Trindle, con una clave propia y solo con los equipos de la lista. Los programas de IA nunca ven las claves personales.

# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = Quitar clave

# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = NOMBRE=valor

# Tip of the button that gives AI programs a key.
settings-ai-give-key = Añadir clave

# Heading of the line for adding a key.
settings-ai-add-key = Añadir una clave

# Heading of the card listing keys given to AI programs.
settings-ai-keys = Claves

# Help text of the keys card (the information button).
settings-ai-keys-about = Los programas de IA nunca reciben las claves y los tokens de la sesión, solo las claves añadidas a la lista.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = Ningún programa de IA instalado
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = El programa no está instalado. Comprueba el nombre.

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Copia de Claude

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Guarda las carpetas y los ajustes de Claude, y las carpetas de proyecto añadidas, en un solo archivo con fecha en la carpeta de copias de Claude. Los datos de inicio de sesión no se incluyen. Claude no debe estar en marcha. Los archivos que reemplazaría se conservan junto a los nuevos.

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = Guardar una copia

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = Restaurar la copia más reciente

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = Añadir carpeta de proyecto

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = Quitar

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = Elige una carpeta de proyecto

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = Trabajando

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = No se pudo terminar. Inténtalo de nuevo.

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = Hecho. { $count } archivos no se incluyeron.

# Red words when Claude is running.
settings-ai-backup-running = Claude está en marcha. Ciérralo e inténtalo de nuevo.

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = Se está guardando o restaurando otra copia. Inténtalo de nuevo más tarde.

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = Nada que guardar o restaurar

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = Esa copia no se puede usar. No se cambió nada.

# Red words when there is too much to save.
settings-ai-backup-too-much = Hay demasiado que guardar. Quita algunas carpetas de proyecto e inténtalo de nuevo.

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = No se pudo añadir la carpeta. Elige otra.
