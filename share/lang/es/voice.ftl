
# machine translated (Spanish), not yet reviewed by a person.

# Said under the ring when a radio is switched on by speaking; the radio's name comes first.
voice-radio-on = { $name } activado

# Said under the ring when a radio is switched off by speaking; the radio's name comes first.
voice-radio-off = { $name } desactivado

# Said under the ring after "brighter" turns the screen up.
voice-brighter = Más brillo

# Said under the ring after "dimmer" turns the screen down.
voice-dimmer = Menos brillo

# Said under the ring when the request is to let the screen rest again.
voice-keep-awake-off = La pantalla puede volver a suspenderse

# Said under the ring when the screen is kept awake.
voice-keep-awake-on = Manteniendo activo

# Said under the ring when the request is to look for updates.
voice-updates = Buscando actualizaciones

# Said under the ring when nothing was heard at all.
voice-nothing-heard = Trindle no oyó nada. Toca el centro del anillo y habla.
# Said under the ring when nothing was heard at all.
# Shown instead of voice-nothing-heard when the desktop has the bar.
voice-nothing-heard-bar = Trindle no oyó nada. Mantén pulsado el botón del menú y habla.

# Said under the ring when the volume goes up.
voice-louder = Más alto

# Said under the ring when the volume goes down.
voice-quieter = Más bajo

# Said under the ring when the sound is switched back on.
voice-sound-on = Sonido activado

# Said under the ring when the sound is muted.
voice-muted = Silenciado

# Said under the ring when the wallpaper changes to the next one.
voice-next-wallpaper = Siguiente fondo de pantalla

# Said under the ring after a screenshot is taken; Pictures is the folder's name.
voice-screenshot-saved = Captura guardada en Imágenes

# Said under the ring when the request is to show every app.
voice-all-apps = Todas las aplicaciones

# SAFETY: needs a human review before it ships
# Said under the ring before shutting down, which waits for a click to confirm.
voice-confirm-power-off = ¿Apagar? Haz clic para confirmar

# SAFETY: needs a human review before it ships
# Said under the ring before restarting, which waits for a click to confirm.
voice-confirm-reboot = ¿Reiniciar? Haz clic para confirmar

# SAFETY: needs a human review before it ships
# Said under the ring before logging out, which waits for a click to confirm.
voice-confirm-logout = ¿Cerrar sesión? Haz clic para confirmar

# Said under the ring when the request is to find an app in Apps; the words the person said for it come in.
voice-looking-for-app = Buscando { $what } en Aplicaciones

# Said under the ring when the request opens Apps (the store).
voice-apps = Aplicaciones

# Said under the ring when the request opens the disks page of Settings; Drives is the page's name.
voice-drives = Unidades

# Said under the ring when the request opens Settings.
voice-settings = Ajustes

# Said under the ring when the request closes the window in front.
voice-closing-window = Cerrando la ventana

# Said under the ring when an open app is closed; the app's name comes in.
voice-closing-app = Cerrando { $name }

# Said under the ring when no app has the name the person said; the name they said comes in.
voice-no-app = No hay ninguna aplicación llamada { $name }

# Said under the ring when a window is brought to the front; the app's name comes in.
voice-showing-app = Mostrando { $name }

# Said under the ring when an app is opened; the app's name comes in.
voice-opening-app = Abriendo { $name }

# Said under the ring when the request was heard but not understood; what was heard comes in.
voice-heard-unknown = Trindle no reconoció el comando “{ $heard }”

# Said in the ring when voice has not been added yet.
voice-optional = La voz es un extra opcional. Añádela en Ajustes, en la página Anillo.
# Said in the ring when voice has not been added yet.
# Shown instead of voice-optional when the desktop has the bar.
voice-optional-bar = La voz es un extra opcional. Añádela en Ajustes, en la página Barra.

# Said in the ring when voice has been added but is switched off.
voice-switched-off = La voz está desactivada. Actívala en Ajustes, en la página Anillo.
# Said in the ring when voice has been added but is switched off.
# Shown instead of voice-switched-off when the desktop has the bar.
voice-switched-off-bar = La voz está desactivada. Actívala en Ajustes, en la página Barra.

# Said in the ring when the microphone cannot be opened; the reason comes after it.
voice-mic-failed = Trindle no pudo acceder al micrófono: { $why }

# Said in the ring when the microphone's recorder would not start.
voice-mic-not-started = Trindle no pudo acceder al micrófono porque el programa de grabación no se inició

# Said in the ring when listening stopped and nothing was recorded.
voice-nothing-recorded = Nada grabado

# Said in the ring when the recording had no speech in it.
voice-nothing-heard-after = Trindle no oyó nada. Toca el centro del anillo y habla.
# Said in the ring when the recording had no speech in it.
# Shown instead of voice-nothing-heard-after when the desktop has the bar.
voice-nothing-heard-after-bar = Trindle no oyó nada. Mantén pulsado el botón del menú y habla.

# Said in the ring when the speech engine failed and gave no reason.
voice-whisper-failed = Whisper falló

# Progress line while the build tools are added for the build; the names of the packages come in.
voice-installing-tools = Instalando herramientas de compilación temporalmente: { $names }

# Progress line while whisper.cpp is built; its version comes in.
voice-building = Compilando whisper.cpp { $version } para el control por voz. Tarda uno o dos minutos.

# Progress line while the speech model is downloaded (148 MB).
voice-fetching-model = Descargando el modelo de voz (148 MB)

# Progress line while the build tools are taken away again.
voice-removing-tools = Eliminando ahora las herramientas de compilación

# Said once voice is added and ready to use.
voice-ready = El control por voz está listo. Abre el anillo, toca el centro y habla.
# Said once voice is added and ready to use.
# Shown instead of voice-ready when the desktop has the bar.
voice-ready-bar = El control por voz está listo. Mantén pulsado el botón del menú y habla.

# Said once voice is removed.
voice-removed = Control por voz eliminado

# Shown in the terminal window that stays open, asking for Enter to close it.
voice-press-enter = Pulsa Intro para cerrar.

# Shown when the command is run with neither install nor remove.
voice-usage = uso: trindle-voice-setup install | remove

# Said when a step of the voice set-up fails. { $program } is the program that was run, with its first word.
voice-step-failed = { $program } falló.

# Said when the whisper.cpp download isn't the one Trindle checks for, so nothing is built from it.
voice-whisper-fingerprint = La descarga de whisper.cpp no es la que Trindle esperaba, así que no se compiló.

# Said when the speech model download isn't the one Trindle checks for, so it isn't installed.
voice-model-fingerprint = La descarga del modelo de voz no es la que Trindle esperaba, así que no se instaló.

# The reason after "Trindle couldn't access the microphone:" when the session has no private folder to keep a recording in.
voice-no-private-folder = no hay ninguna carpeta privada disponible.
