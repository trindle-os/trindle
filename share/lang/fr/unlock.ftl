
# machine translated (French), not yet reviewed by a person.

# SAFETY: needs a human review before it ships
# Heading of the box when the question that came with it was empty.
unlock-title-default = Mot de passe du disque

# SAFETY: needs a human review before it ships
# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
unlock-title-encryption = Saisissez le mot de passe du disque

# SAFETY: needs a human review before it ships
# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = Afficher

# SAFETY: needs a human review before it ships
# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = Masquer

# Key hint under the box: F1 restarts the computer.
unlock-restart = Redémarrer

# Key hint under the box: F2 turns the computer off.
unlock-turn-off = Éteindre

# SAFETY: needs a human review before it ships
# Red line inside the card when Enter is pressed with nothing typed.
unlock-type-first = Tapez le mot de passe, puis appuyez sur Entrée

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = La puce de sécurité n'a pas déverrouillé le disque. Une mise à jour du BIOS peut en être la cause.

# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = Pour la réactiver : Réglages, Matériel, Réutiliser la puce.

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = Puce de sécurité introuvable. Elle est peut-être coupée dans le BIOS.

# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = Réactivez-la dans le BIOS pour démarrer sans mot de passe.

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = Saisissez le PIN ou le mot de passe du disque

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PIN incorrect

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = Trop de PIN incorrects.

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = La puce de sécurité est verrouillée après trop de PIN incorrects.

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = Fichiers de démarrage modifiés : la puce n'a pas déverrouillé le disque.

# Second line under unlock-start-changed.
unlock-start-changed-fix = Normal après une mise à jour.

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = Vérifier d'abord le code sur le téléphone.

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = Pas de code : fichiers de démarrage modifiés.

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = Saisir le mot de passe uniquement si Trindle l'a annoncé.

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = Nouveau code PIN, 6 à 12 chiffres

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = Répéter le nouveau code PIN

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = Code PIN plus long requis. Échap pour passer.
