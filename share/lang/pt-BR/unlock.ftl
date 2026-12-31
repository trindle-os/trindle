
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Heading of the box when the question that came with it was empty.
# SAFETY: needs a human review before it ships
unlock-title-default = Senha do disco

# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
# SAFETY: needs a human review before it ships
unlock-title-encryption = Digite a senha do disco

# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = Mostrar

# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = Ocultar

# Key hint under the box: F1 restarts the computer.
unlock-restart = Reiniciar

# Key hint under the box: F2 turns the computer off.
unlock-turn-off = Desligar

# Red line inside the card when Enter is pressed with nothing typed.
# SAFETY: needs a human review before it ships
unlock-type-first = Digite a senha e pressione Enter

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = O chip de segurança não destravou o disco. Uma atualização da BIOS pode causar isso.

# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = Para ligar de novo: Configurações, Hardware, Usar o chip de novo.

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = Chip de segurança não encontrado. Pode estar desligado na BIOS.

# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = Ligue-o de novo na BIOS para iniciar sem a senha.

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = Digite o PIN ou a senha do disco

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PIN incorreto

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = PINs incorretos demais.

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = O chip de segurança foi bloqueado após PINs incorretos demais.

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = Os arquivos de inicialização mudaram, então o chip não desbloqueou o disco.

# Second line under unlock-start-changed.
unlock-start-changed-fix = Normal após uma atualização.

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = Conferir primeiro o código no telefone.

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = Sem código: os arquivos de inicialização mudaram.

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = Digitar a senha só se o Trindle avisou.

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = Novo PIN, de 6 a 12 dígitos

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = Repetir novo PIN

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = PIN mais longo necessário. Esc pula.
