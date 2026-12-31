
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Name of the Users page, in the page list and as its heading.
settings-users-title = Usuários

# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = contas pessoas senha foto imagem administrador impressão digital dedo leitor de digitais

# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = Aguardando a senha…

# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = Ninguém é administrador, então ninguém pode instalar ou alterar coisas para todos.

# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = Uma pessoa usa o computador e é administradora.

# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = Uma pessoa usa o computador.

# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
        [one] { $n } pessoa usa o computador e é administradora.
       *[other] { $n } pessoas usam o computador. A pessoa conectada é administradora.
    }

# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
        [one] { $n } pessoa usa o computador e é administradora.
       *[other] { $n } pessoas usam o computador. Uma é administradora.
    }

# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
        [one] { $n } pessoa usa o computador. { $a } são administradoras.
       *[other] { $n } pessoas usam o computador. { $a } são administradoras.
    }

# Under a person's name on their card when the card is yours.
settings-users-this-is-you = Conectado agora

# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = Nome de login

# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = Escolher uma foto

# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = Imagens

# Tip of the round button on a person's card that changes their password.
settings-users-change-password = Trocar senha

# Tip of the round button on a person's card that deletes them and their files.
# SAFETY: needs a human review before it ships
settings-users-delete = Excluir conta e arquivos

# Said beside a person once they are deleted.
# SAFETY: needs a human review before it ships
settings-users-deleted = Excluído

# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
# SAFETY: needs a human review before it ships
settings-users-administrator = Administrador

# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = Não é possível remover os direitos de administrador da conta em uso.

# Said beside a person after they are made an administrator.
settings-users-admin-now = Agora é administrador

# Said beside a person after they stop being an administrator.
# SAFETY: needs a human review before it ships
settings-users-admin-no-longer = Não é mais administrador

# Typing box in the change password form, for your own current password.
# SAFETY: needs a human review before it ships
settings-users-current-password = Senha atual

# Typing box in the change password form for the new password.
# SAFETY: needs a human review before it ships
settings-users-new-password = Nova senha

# Typing box in the change password form where the new password is typed again.
settings-users-again = Repetir senha

# Button in the change password form that saves the new password.
settings-users-save = Salvar

# Spoken name of the Save button in the change password form.
settings-users-save-new = Salvar senha

# Tip of the button that closes a form on the Users page without saving.
# SAFETY: needs a human review before it ships
settings-users-cancel = Cancelar

# Red words in the change password form when your current password was left empty.
settings-users-need-current = Digite também a senha atual, para que os logins salvos continuem funcionando.

# Red words in the change password form when the new password is too short.
settings-users-at-least-8 = Use pelo menos 8 caracteres.

# Red words in the change password form when the two new passwords differ.
settings-users-no-match = As senhas não são iguais.

# Said beside a person once their password is changed.
settings-users-password-changed = Senha trocada

# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = Senha trocada, mas os logins salvos ainda usam a antiga.

# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = Escolha uma imagem PNG, JPG ou WebP.

# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = Não foi possível trocar a foto. Tente de novo.

# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = A foto aparece na tela de login, mas o Trindle não conseguiu compartilhá-la com outros programas.

# Heading of the form for adding a person.
settings-users-add-someone = Adicionar alguém

# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = Conta nova

# Typing box in the Add someone form for the person's full name.
settings-users-full-name = Nome completo

# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = Nome de login, em minúsculas

# Typing box in the Add someone form for the first password.
# SAFETY: needs a human review before it ships
settings-users-password = Senha

# Tip of the button that adds the new person.
settings-users-add-this = Adicionar pessoa

# Red words when the login name typed is not allowed.
settings-users-login-rules = Um nome de login usa letras minúsculas e números, e começa por uma letra.

# Red words when the new person's password is too short.
settings-users-password-8 = A senha precisa ter pelo menos 8 caracteres.

# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name } já existe.

# Heading of the Saved logins card.
settings-users-saved-logins = Logins salvos

# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
settings-users-kept-trindle = No chaveiro do Trindle

# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
settings-users-kept-gnome = No chaveiro do GNOME

# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = O Trindle não conseguiu passá-los ao entrar.

# Tip of the button that moves saved logins to Trindle's keyring.
settings-users-move-keyring = Passar para o chaveiro do Trindle

# Typing box for your password in the form for moving saved logins.
settings-users-your-password = Senha de login

# Tip of the button that starts moving the saved logins.
settings-users-go-ahead = Passar agora

# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
# SAFETY: needs a human review before it ships
settings-users-password-for = Senha de { $name }

# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = Digite a senha de login.

# Said beside the Saved logins line while they are copied.
settings-users-copying = Copiando os logins salvos…

# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = { $n } copiados

# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
settings-users-nothing-moved =
    { $n ->
        [one] Nada foi passado ainda. Digite a senha de { $names }.
        [many] Nada foi passado ainda. Digite as senhas de { $names }.
       *[other] Nada foi passado ainda. Digite as senhas de { $names }.
    }

# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = Não foi possível terminar. Tente de novo.

# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = Verificando as contas…

# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = Pessoas

# Under the Administrator line of the placeholder card.
settings-users-looking = Carregando…

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = Impressões digitais

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = Adicionar impressão digital

# Name of the list for choosing which finger to add.
settings-users-fingers-which = Dedo

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = Adicionar dedo

# Name of the button that stops adding a finger.
settings-users-fingers-stop = Parar

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = Remover impressão digital

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = { $done } de { $all } toques

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = { $done } de { $all } passadas

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = Toque, levante, repita

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = Passe um dedo pelo leitor

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = O leitor não conseguiu ler. Toque nele de novo.

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = O leitor não conseguiu ler. Passe o dedo de novo.

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = Aguardando a senha. Ainda não toque no leitor.

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = Aguardando o celular e depois a senha. Ainda não toque no leitor.

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = Não foi possível ler. Toque de novo, apertando um pouco mais e sem mexer o dedo.

# While adding: a swipe was too short.
settings-users-fingers-retry-short = Passada curta demais. Passe de novo, de um lado ao outro.

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = Dedo fora do centro. Toque de novo com o dedo no meio.

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = Levante o dedo e toque de novo.

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = Esse dedo já está guardado no leitor, talvez por outro sistema, e não pode ser mostrado aqui. Tente outro dedo.

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = Número máximo de digitais atingido.

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = O leitor foi desconectado.

# Red words when another program is using the reader.
settings-users-fingers-busy = Outro programa está usando o leitor. Tente de novo daqui a pouco.

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = Nada foi adicionado. A senha não foi informada.

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = Nenhum toque foi detectado por um tempo, então a adição parou. Tente de novo.

# Red words when adding failed for any other reason.
settings-users-fingers-failed = Não foi possível adicionar a impressão digital. Tente de novo.

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = Não foi possível ler as impressões digitais salvas. Tente de novo.

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = Não foi possível remover a impressão digital, então ela ainda desbloqueia a tela. Tente de novo.

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = A impressão digital continua salva. A senha não foi informada.

# The names of the fingers.
settings-users-finger-right-index = Indicador direito

settings-users-finger-left-index = Indicador esquerdo

settings-users-finger-right-thumb = Polegar direito

settings-users-finger-left-thumb = Polegar esquerdo

settings-users-finger-right-middle = Dedo médio direito

settings-users-finger-left-middle = Dedo médio esquerdo

settings-users-finger-right-ring = Anelar direito

settings-users-finger-left-ring = Anelar esquerdo

settings-users-finger-right-little = Mindinho direito

settings-users-finger-left-little = Mindinho esquerdo

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = Entrar automaticamente

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = O chaveiro continua bloqueado

# Said beside a person after automatic login is turned on.
settings-users-auto-now = Entra automaticamente

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = Pede a senha
