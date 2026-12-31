
# machine translated (Spanish), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = Nadie revisa estos proyectos. Cada descarga se compara con la suma de comprobación de GitHub cuando la hay; las firmas no se comprueban.

# What a project with nothing to install here is told as.
store-gh-no-files = Las versiones del proyecto no tienen ningún archivo AppImage, Flatpak ni .deb para el equipo.

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub no tiene versiones del proyecto.

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = Buscando una clave en el llavero

# SAFETY: needs a human review before it ships
# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = Hay una clave guardada

# SAFETY: needs a human review before it ships
# In the GitHub key's box: no key is stored.
store-gh-keyis-none = No hay ninguna clave guardada

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = No hay llavero, así que no se puede guardar una clave

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = La clave de GitHub sigue en un archivo de texto antiguo, que Trindle ya no lee. { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } Por eso Trindle usa GitHub sin clave, aunque haya una guardada.

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle no puede enviar la clave de GitHub guardada porque tiene un espacio o un salto de línea, así que GitHub se usa sin clave. Elimina la clave y pégala de nuevo.

# SAFETY: needs a human review before it ships
# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = No se pudo eliminar el archivo.

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = El llavero no la guardó, así que Trindle usa GitHub sin clave.

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = Una clave es una sola línea sin espacios. La clave pegada tiene un salto de línea o un espacio. Pega solo la clave.

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub ha dejado de responder por ahora, porque { $which }. { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub ha dejado de responder por ahora, porque { $which }. { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = Inténtalo de nuevo más tarde.

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
        [one] Debería volver a responder en aproximadamente un minuto.
       *[other] Debería volver a responder en aproximadamente { $n } minutos.
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = permite 30 búsquedas por minuto

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = permite 10 búsquedas por minuto

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = se agotaron las 5000 solicitudes por hora que permite la clave

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = permite 60 consultas por hora desde una misma dirección sin clave

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = Una clave de GitHub lo eleva a 5000. Pulsa el botón de la llave, arriba a la derecha en Buscar en GitHub.

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub no aceptó la clave. Crea una nueva o elimina la anterior con el botón de la llave, arriba a la derecha en Buscar en GitHub.

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub devolvió { $code }.

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub bloqueó la solicitud, aunque no se ha llegado al límite.

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub bloqueó la solicitud: { $why }.

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [one] Trindle no pudo examinar 1 proyecto que encontró, así que no aparece en la lista
       *[other] Trindle no pudo examinar { $n } proyectos que encontró, así que no aparecen en la lista
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }.

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }.

# Red words when GitHub could not be reached.
store-gh-unreached = No se pudo conectar con GitHub.

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = No se buscaron los proyectos que mencionan AppImage, porque GitHub no respondió. { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = Descargando

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = Instalando

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = La descarga no terminó. { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = La descarga no coincide con la suma de comprobación de GitHub, así que no se instaló.
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = La dirección no empieza por https.

# The size of a download that is under a megabyte.
store-size-under = menos de 1 MB
