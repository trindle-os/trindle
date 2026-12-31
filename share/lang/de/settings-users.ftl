
# machine translated (German), not yet reviewed by a person.

# Name of the Users page, in the page list and as its heading.
settings-users-title = Benutzer

# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = konten benutzer personen passwort bild foto administrator fingerabdruck finger leser

# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = Warten auf das Passwort …

# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = Niemand ist Administrator, daher kann niemand etwas für alle installieren oder ändern.

# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = Eine Person nutzt den Computer, ein Administrator.

# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = Eine Person nutzt den Computer.

# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
        [one] { $n } Person nutzt den Computer, ein Administrator.
       *[other] { $n } Personen nutzen den Computer. Die angemeldete Person ist Administrator.
    }

# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
        [one] { $n } Person nutzt den Computer, ein Administrator.
       *[other] { $n } Personen nutzen den Computer. Eine ist Administrator.
    }

# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
        [one] { $n } Person nutzt den Computer. { $a } sind Administratoren.
       *[other] { $n } Personen nutzen den Computer. { $a } sind Administratoren.
    }

# Under a person's name on their card when the card is yours.
settings-users-this-is-you = Jetzt angemeldet

# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = Anmeldename

# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = Ein Bild auswählen

# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = Bilder

# Tip of the round button on a person's card that changes their password.
settings-users-change-password = Passwort ändern

# Tip of the round button on a person's card that deletes them and their files.
# SAFETY: needs a human review before it ships
settings-users-delete = Konto und Dateien löschen

# Said beside a person once they are deleted.
# SAFETY: needs a human review before it ships
settings-users-deleted = Gelöscht

# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
# SAFETY: needs a human review before it ships
settings-users-administrator = Administrator

# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = Dem verwendeten Konto können die Administratorrechte nicht entzogen werden.

# Said beside a person after they are made an administrator.
settings-users-admin-now = Jetzt Administrator

# Said beside a person after they stop being an administrator.
# SAFETY: needs a human review before it ships
settings-users-admin-no-longer = Kein Administrator mehr

# Typing box in the change password form, for your own current password.
# SAFETY: needs a human review before it ships
settings-users-current-password = Aktuelles Passwort

# Typing box in the change password form for the new password.
# SAFETY: needs a human review before it ships
settings-users-new-password = Neues Passwort

# Typing box in the change password form where the new password is typed again.
settings-users-again = Passwort wiederholen

# Button in the change password form that saves the new password.
settings-users-save = Speichern

# Spoken name of the Save button in the change password form.
settings-users-save-new = Passwort speichern

# Tip of the button that closes a form on the Users page without saving.
# SAFETY: needs a human review before it ships
settings-users-cancel = Abbrechen

# Red words in the change password form when your current password was left empty.
settings-users-need-current = Auch das aktuelle Passwort eingeben, damit gespeicherte Anmeldungen weiter funktionieren.

# Red words in the change password form when the new password is too short.
# SAFETY: needs a human review before it ships
settings-users-at-least-8 = Verwende mindestens 8 Zeichen.

# Red words in the change password form when the two new passwords differ.
settings-users-no-match = Die Passwörter stimmen nicht überein.

# Said beside a person once their password is changed.
# SAFETY: needs a human review before it ships
settings-users-password-changed = Passwort geändert

# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = Passwort geändert, aber gespeicherte Anmeldungen verwenden noch das alte.

# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = Ein PNG-, JPG- oder WebP-Bild wählen.

# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = Das Bild konnte nicht geändert werden. Erneut versuchen.

# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = Das Bild erscheint auf dem Anmeldebildschirm, aber Trindle konnte es nicht mit anderen Programmen teilen.

# Heading of the form for adding a person.
settings-users-add-someone = Jemanden hinzufügen

# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = Neues Konto

# Typing box in the Add someone form for the person's full name.
settings-users-full-name = Vollständiger Name

# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = Anmeldename, Kleinbuchstaben

# Typing box in the Add someone form for the first password.
# SAFETY: needs a human review before it ships
settings-users-password = Passwort

# Tip of the button that adds the new person.
settings-users-add-this = Person hinzufügen

# Red words when the login name typed is not allowed.
settings-users-login-rules = Anmeldenamen bestehen aus Kleinbuchstaben und Ziffern und beginnen mit einem Buchstaben.

# Red words when the new person's password is too short.
# SAFETY: needs a human review before it ships
settings-users-password-8 = Das Passwort braucht mindestens 8 Zeichen.

# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name } gibt es bereits.

# Heading of the Saved logins card.
# SAFETY: needs a human review before it ships
settings-users-saved-logins = Gespeicherte Anmeldungen

# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
settings-users-kept-trindle = Im Schlüsselbund von Trindle

# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
settings-users-kept-gnome = Im Schlüsselbund von GNOME

# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = Trindle konnte sie bei der Anmeldung nicht verschieben.

# Tip of the button that moves saved logins to Trindle's keyring.
settings-users-move-keyring = Zum Schlüsselbund von Trindle verschieben

# Typing box for your password in the form for moving saved logins.
settings-users-your-password = Anmeldepasswort

# Tip of the button that starts moving the saved logins.
settings-users-go-ahead = Jetzt verschieben

# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
# SAFETY: needs a human review before it ships
settings-users-password-for = Passwort für { $name }

# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = Das Anmeldepasswort eingeben.

# Said beside the Saved logins line while they are copied.
settings-users-copying = Gespeicherte Anmeldungen werden kopiert …

# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = { $n } kopiert

# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
# SAFETY: needs a human review before it ships
settings-users-nothing-moved =
    { $n ->
        [one] Noch nichts verschoben. Gib das Passwort für { $names } ein.
       *[other] Noch nichts verschoben. Gib die Passwörter für { $names } ein.
    }

# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = Konnte nicht abgeschlossen werden. Erneut versuchen.

# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = Konten werden geprüft …

# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = Personen

# Under the Administrator line of the placeholder card.
settings-users-looking = Wird geladen …

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = Fingerabdrücke

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = Fingerabdruck hinzufügen

# Name of the list for choosing which finger to add.
settings-users-fingers-which = Finger

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = Finger hinzufügen

# Name of the button that stops adding a finger.
settings-users-fingers-stop = Anhalten

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = Fingerabdruck entfernen

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = { $done } von { $all } Berührungen

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = { $done } von { $all } Wischbewegungen

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = Berühren, abheben, wiederholen

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = Finger über den Leser ziehen

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = Der Leser konnte das nicht lesen. Berühre ihn noch einmal.

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = Der Leser konnte das nicht lesen. Ziehe noch einmal.

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = Warte auf das Passwort. Den Leser noch nicht berühren.

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = Warte auf das Telefon, dann auf das Passwort. Den Leser noch nicht berühren.

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = Konnte nicht gelesen werden. Noch einmal berühren, etwas fester drücken und still halten.

# While adding: a swipe was too short.
settings-users-fingers-retry-short = Zu kurz gestrichen. Noch einmal ganz darüberstreichen.

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = Finger nicht mittig. Noch einmal mit dem Finger in der Mitte berühren.

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = Finger abheben, dann noch einmal berühren.

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = Dieser Finger ist schon im Leser gespeichert, vielleicht von einem anderen System, und kann hier nicht angezeigt werden. Versuche einen anderen Finger.

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = Maximale Anzahl an Fingerabdrücken erreicht.

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = Der Leser wurde abgesteckt.

# Red words when another program is using the reader.
settings-users-fingers-busy = Ein anderes Programm nutzt den Leser. Versuche es gleich noch einmal.

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = Nichts hinzugefügt. Das Passwort wurde nicht eingegeben.

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = Eine Weile keine Berührung erkannt, daher wurde das Hinzufügen beendet. Erneut versuchen.

# Red words when adding failed for any other reason.
settings-users-fingers-failed = Fingerabdruck ließ sich nicht hinzufügen. Erneut versuchen.

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = Gespeicherte Fingerabdrücke nicht lesbar. Erneut versuchen.

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = Fingerabdruck ließ sich nicht entfernen und entsperrt den Bildschirm weiterhin. Erneut versuchen.

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = Der Fingerabdruck ist noch gespeichert. Das Passwort wurde nicht eingegeben.

# The names of the fingers.
settings-users-finger-right-index = Rechter Zeigefinger

settings-users-finger-left-index = Linker Zeigefinger

settings-users-finger-right-thumb = Rechter Daumen

settings-users-finger-left-thumb = Linker Daumen

settings-users-finger-right-middle = Rechter Mittelfinger

settings-users-finger-left-middle = Linker Mittelfinger

settings-users-finger-right-ring = Rechter Ringfinger

settings-users-finger-left-ring = Linker Ringfinger

settings-users-finger-right-little = Rechter kleiner Finger

settings-users-finger-left-little = Linker kleiner Finger

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = Automatisch anmelden

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = Schlüsselbund bleibt gesperrt

# Said beside a person after automatic login is turned on.
settings-users-auto-now = Meldet sich automatisch an

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = Fragt nach dem Passwort
