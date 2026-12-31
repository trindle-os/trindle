# machine translated (French), not yet reviewed by a person.

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = Matériel

# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = matériel appareils périphériques pilotes pilote micrologiciel pci usb graphique audio son réseau bluetooth stockage caméra clavier souris manquant problème puce

# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
        [one] { $n } appareil a un pilote qui fonctionne.
       *[other] Les { $n } appareils ont tous un pilote qui fonctionne.
    }

# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
        [one] { $n } appareil demande votre attention.
       *[other] { $n } appareils demandent votre attention.
    }

# Card names, one for each kind of device.
settings-hardware-kind-graphics = Graphique

settings-hardware-kind-sound = Son

settings-hardware-kind-network = Réseau

settings-hardware-kind-bluetooth = Bluetooth

settings-hardware-kind-storage = Stockage

settings-hardware-kind-input = Claviers et souris

settings-hardware-kind-camera = Caméras

settings-hardware-kind-other = Autres

# Under a device that works; name is the driver's name.
settings-hardware-driver = Fonctionne. Pilote : { $name }

# Under a device that works when the driver's name is not known.
settings-hardware-working = Fonctionne

# Under a device that has no driver.
settings-hardware-no-driver = Pas de pilote

# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = Micrologiciel manquant

# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = Aucun pilote utilisé

# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = Appareil inconnu { $id }

# Card name.
settings-hardware-chip = Puce de sécurité

# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = La puce n'a pas déverrouillé le disque au démarrage, donc le mot de passe a été demandé. Une mise à jour du BIOS en est souvent la cause.
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = Le disque n'a pas de clé de puce, donc il demande le mot de passe.

# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = Réutiliser la puce

# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = Mot de passe du disque

# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = Annuler

# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = Tapez d'abord le mot de passe du disque.

# Beside the line while it works.
settings-hardware-chip-waiting = Configuration de la puce

# Once it worked.
settings-hardware-chip-done = La puce déverrouillera le disque dès le prochain démarrage.

# Card name.
settings-hardware-wl = Pilote Wi-Fi

# The card's line.
settings-hardware-wl-line = Pilote Wi-Fi de Broadcom

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = Installer le pilote Wi-Fi

# Beside the line while it installs.
settings-hardware-wl-working = Installation du pilote Wi-Fi

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = Installé. Si le Wi-Fi n'apparaît pas dans Réseau, redémarrez.

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = Le pilote Wi-Fi n'a pas été installé.

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = Mot de passe pour l'écran bleu

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = Redémarrez pour terminer, en suivant les étapes ci-dessous.

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = Nouveau PIN
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = Répéter le PIN
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = Les deux PIN ne correspondent pas.

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = En attente du mot de passe du disque. D'ici là, la puce déverrouille comme avant.
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = Ensuite, chaque nouveau noyau ou chargeur de démarrage demandera une fois le mot de passe du disque.
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = Le prochain démarrage demandera une fois le mot de passe du disque.

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = Passer

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = Mot de passe oublié

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = Nouveau mot de passe du disque

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = Répéter

# Button that sets the new disk password.
settings-hardware-chip-set-password = Définir le mot de passe

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = Les mots de passe ne correspondent pas.

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = Saisissez un nouveau mot de passe du disque.

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = Fait. La puce déverrouillera le disque dès le prochain démarrage.

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = Mot de passe défini.

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = PIN

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = Fichiers de démarrage modifiés en dehors d'une mise à jour.
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = Ce n'est pas le démarrage habituel de Trindle.
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = Les clés Secure Boot ont changé. Sans mise à jour du firmware, l'ordinateur a peut-être été modifié par quelqu'un.
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot est désactivé. Activez-le dans le BIOS pour utiliser la puce.
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = Le firmware et les clés Secure Boot ont changé. Sans mise à jour du firmware, l'ordinateur a peut-être été modifié par quelqu'un.
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = Approuver le changement de clés
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = Approuver les changements
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = La puce n'ouvre plus le disque.
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = En-tête du disque modifié en dehors de Trindle.
settings-hardware-chip-older-left = Ancienne clé non supprimée

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = Code du téléphone

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = Afficher le code
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = Réparer les fichiers de démarrage
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = Réparé. Redémarrez l'ordinateur.
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = Nécessite un démarrage UEFI.
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = Nécessite un démarrage UEFI 64 bits.
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = Le micrologiciel ou le pilote d'une carte a changé. Sans mise à jour du micrologiciel ni nouvelle carte, quelqu'un a peut-être trafiqué l'ordinateur.
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = Approuver le changement de micrologiciel
