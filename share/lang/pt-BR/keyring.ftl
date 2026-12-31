
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = Iniciar chaveiro

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = Desbloquear chaveiro

# SAFETY: needs a human review before it ships
# Heading over the password box, and the tip shown in the box while it is empty.
keyring-password = Senha

# SAFETY: needs a human review before it ships
# Main button at the bottom of the password window that checks the password.
keyring-unlock = Desbloquear

# SAFETY: needs a human review before it ships
# Button at the bottom of the password window that closes it without unlocking.
keyring-cancel = Cancelar


# Shown under the password box while the password is being checked.
keyring-checking = Verificando…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = Um programa quer guardar uma senha em segurança. Digite a senha de login para iniciar o chaveiro. Depois ele abre sozinho no login.

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = A senha de login não é a que foi usada para criar o chaveiro. Digite a antiga uma vez. Depois o chaveiro abre sozinho no login.

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = Nenhuma senha foi digitada no login (impressão digital ou login automático), por isso o chaveiro não pôde abrir sozinho. Digite a senha de login.

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = Um programa quer uma senha guardada. Digite a senha de login para desbloquear o chaveiro.

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = O chaveiro parou

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = Senha do chaveiro errada

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = O arquivo do chaveiro está danificado, por isso o Trindle não o alterou

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = Senha de login errada

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = Senha errada.

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = O chaveiro antigo não parou.

# SAFETY: needs a human review before it ships
# Said when the keyring is locked and cannot be used.
keyring-error-locked = O chaveiro está bloqueado

# SAFETY: needs a human review before it ships
# Said when the password given does not open the keyring.
keyring-error-wrong-password = Senha do chaveiro incorreta

# Said when the collection or item asked for is not there.
keyring-error-no-such = Esse item não existe

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = O arquivo do chaveiro está danificado


# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = Solicitado por { $program }

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = O chaveiro está iniciando. Tente de novo.

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = um programa que se chama { $name }
# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = O chaveiro não consegue usar algumas das letras dessa senha.

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = Um Trindle mais novo criou o chaveiro, então ele não foi alterado

# Said when the keyring could not be written because the disk is full.
keyring-error-full = O disco está cheio, então o chaveiro não foi alterado

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = Não é possível gravar na pasta pessoal, então o chaveiro não foi alterado

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = Não foi possível gravar o chaveiro, então ele continua como estava
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = O chaveiro não tem uma pasta para ser guardado
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = Não foi possível trancar o chaveiro, então ele continua como estava

# Said when another program was writing the keyring for too long.
keyring-error-busy = Outro programa está gravando o chaveiro. Tente de novo.
