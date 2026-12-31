
# machine translated (German), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = Niemand prüft diese Projekte. Jeder Download wird mit der Prüfsumme von GitHub abgeglichen, wenn es eine gibt; Signaturen werden nicht geprüft.

# What a project with nothing to install here is told as.
store-gh-no-files = Die Veröffentlichungen des Projekts haben keine AppImage-, Flatpak- oder .deb-Datei für den Computer.

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub hat keine Veröffentlichungen für das Projekt.

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = Im Schlüsselbund wird nach einem Schlüssel gesucht

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = Ein Schlüssel ist gespeichert

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = Es ist kein Schlüssel gespeichert

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = Es gibt keinen Schlüsselbund, daher kann kein Schlüssel gespeichert werden

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = Der GitHub-Schlüssel liegt noch in einer alten einfachen Datei, die Trindle nicht mehr liest. { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } Deshalb nutzt Trindle GitHub ohne Schlüssel, auch wenn einer gespeichert ist.

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle kann den gespeicherten GitHub-Schlüssel nicht senden, weil er ein Leerzeichen oder einen Zeilenumbruch enthält. Deshalb wird GitHub ohne Schlüssel genutzt. Den Schlüssel entfernen und neu einfügen.

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = Die Datei konnte nicht entfernt werden.

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = Der Schlüsselbund hat ihn nicht gespeichert. Deshalb benutzt Trindle GitHub ohne Schlüssel.

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = Ein Schlüssel ist eine Zeile ohne Leerzeichen. Der eingefügte Schlüssel enthält einen Zeilenumbruch oder ein Leerzeichen. Nur den Schlüssel einfügen.

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub antwortet vorerst nicht mehr, weil { $which }. { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub antwortet vorerst nicht mehr, weil { $which }. { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = Versuche es später noch einmal.

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
        [one] Es sollte in etwa einer Minute wieder antworten.
       *[other] Es sollte in etwa { $n } Minuten wieder antworten.
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = es 30 Suchen pro Minute erlaubt

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = es 10 Suchen pro Minute erlaubt

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = die 5.000 Anfragen pro Stunde, die der Schlüssel erlaubt, aufgebraucht sind

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = es von einer Adresse ohne Schlüssel 60 Anfragen pro Stunde erlaubt

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = Mit einem GitHub-Schlüssel steigt das auf 5.000. Drücke oben rechts bei „GitHub durchsuchen“ auf die Schlüssel-Taste.

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub hat den Schlüssel nicht akzeptiert. Mit der Schlüssel-Taste oben rechts bei „GitHub durchsuchen“ einen neuen erstellen oder den alten entfernen.

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub hat { $code } zurückgegeben.

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub hat die Anfrage blockiert, obwohl das Limit nicht erreicht ist.

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub hat die Anfrage blockiert: { $why }.

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [one] Trindle konnte 1 gefundenes Projekt nicht ansehen, daher ist es nicht aufgelistet
       *[other] Trindle konnte { $n } gefundene Projekte nicht ansehen, daher sind sie nicht aufgelistet
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }.

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }.

# Red words when GitHub could not be reached.
store-gh-unreached = GitHub war nicht erreichbar.

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = Projekte, die AppImage erwähnen, wurden nicht gesucht, weil GitHub nicht geantwortet hat. { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = Wird heruntergeladen

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = Wird installiert

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = Der Download wurde nicht fertig. { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = Der Download passt nicht zur Prüfsumme von GitHub und wurde daher nicht installiert.
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = Die Adresse beginnt nicht mit https.

# The size of a download that is under a megabyte.
store-size-under = unter 1 MB
