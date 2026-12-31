# machine translated (Spanish), not yet reviewed by a person.

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = Hardware

# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = hardware dispositivos controladores controlador firmware pci usb gráficos sonido red bluetooth almacenamiento cámara teclado ratón falta problema chip

# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
        [one] { $n } dispositivo tiene un controlador que funciona.
       *[other] Los { $n } dispositivos tienen controladores que funcionan.
    }

# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
        [one] { $n } dispositivo necesita atención.
       *[other] { $n } dispositivos necesitan atención.
    }

# Card names, one for each kind of device.
settings-hardware-kind-graphics = Gráficos

settings-hardware-kind-sound = Sonido

settings-hardware-kind-network = Red

settings-hardware-kind-bluetooth = Bluetooth

settings-hardware-kind-storage = Almacenamiento

settings-hardware-kind-input = Teclados y ratones

settings-hardware-kind-camera = Cámaras

settings-hardware-kind-other = Otros

# Under a device that works; name is the driver's name.
settings-hardware-driver = Funciona. Controlador: { $name }

# Under a device that works when the driver's name is not known.
settings-hardware-working = Funciona

# Under a device that has no driver.
settings-hardware-no-driver = Sin controlador

# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = Falta el firmware

# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = Sin controlador en uso

# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = Dispositivo desconocido { $id }

# Card name.
settings-hardware-chip = Chip de seguridad

# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = El chip no desbloqueó el disco al arrancar, así que se pidió la contraseña. Una actualización de la BIOS es una causa habitual.
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = El disco no tiene clave del chip, así que pide la contraseña.

# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = Usar el chip otra vez

# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = Contraseña del disco

# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = Cancelar

# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = Escribe primero la contraseña del disco.

# Beside the line while it works.
settings-hardware-chip-waiting = Configurando el chip

# Once it worked.
settings-hardware-chip-done = El chip desbloqueará el disco desde el próximo arranque.

# Card name.
settings-hardware-wl = Controlador Wi-Fi

# The card's line.
settings-hardware-wl-line = Controlador Wi-Fi de Broadcom

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = Instalar controlador Wi-Fi

# Beside the line while it installs.
settings-hardware-wl-working = Instalando controlador Wi-Fi

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = Instalado. Si el Wi-Fi no aparece en Red, reinicia.

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = No se instaló el controlador Wi-Fi.

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = Contraseña para la pantalla azul

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = Reinicia para terminar, siguiendo los pasos de abajo.

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = Nuevo PIN
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = Repite el PIN
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = Los dos PIN no coinciden.

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = Esperando la contraseña del disco. Hasta entonces, el chip desbloquea como antes.
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = Después, cada núcleo o cargador de arranque nuevo pedirá una vez la contraseña del disco.
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = El próximo arranque pedirá una vez la contraseña del disco.

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = Mover

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = Contraseña olvidada

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = Nueva contraseña del disco

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = Repetir

# Button that sets the new disk password.
settings-hardware-chip-set-password = Establecer contraseña

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = Las contraseñas no coinciden.

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = Escriba una nueva contraseña del disco.

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = Movido. El chip desbloqueará el disco desde el próximo arranque.

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = Contraseña establecida.

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = PIN

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = Los archivos de arranque cambiaron fuera de una actualización.
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = Este no es el arranque habitual de Trindle.
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = Las claves de Secure Boot cambiaron. Sin una actualización de firmware, alguien pudo haber manipulado el equipo.
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot está desactivado. Actívalo en la BIOS para usar el chip.
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = El firmware y las claves de Secure Boot cambiaron. Sin una actualización de firmware, alguien pudo haber manipulado el equipo.
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = Aprobar cambio de claves
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = Aprobar cambios
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = El chip ya no abre el disco.
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = Cabecera del disco cambiada fuera de Trindle.
settings-hardware-chip-older-left = Clave anterior no eliminada

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = Código del teléfono

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = Mostrar código
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = Reparar archivos de arranque
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = Reparado. Reinicia el equipo.
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = Necesita arranque UEFI.
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = Necesita arranque UEFI de 64 bits.
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = El firmware o el controlador de una tarjeta ha cambiado. Si no hubo una actualización de firmware ni una tarjeta nueva, puede que alguien haya manipulado el equipo.
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = Aprobar el cambio de firmware
