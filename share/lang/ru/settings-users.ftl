# machine translated (Russian), not yet reviewed by a person.

# Name of the Users page, in the page list and as its heading.
settings-users-title = Пользователи

# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = учётные записи аккаунты люди пароль картинка фото аватар администратор отпечаток пальца сканер fingerprint

# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = Ожидание пароля…

# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = Администраторов нет, поэтому никто не может устанавливать или менять что-либо для всех.

# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = Компьютером пользуется один человек, администратор.

# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = Компьютером пользуется один человек.

# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
        [one] Компьютером пользуется { $n } человек, администратор.
        [few] Компьютером пользуются { $n } человека. Вошедший пользователь администратор.
        [many] Компьютером пользуются { $n } человек. Вошедший пользователь администратор.
       *[other] Компьютером пользуются { $n } человека. Вошедший пользователь администратор.
    }

# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
        [one] Компьютером пользуется { $n } человек, администратор.
        [few] Компьютером пользуются { $n } человека. Один из них администратор.
        [many] Компьютером пользуются { $n } человек. Один из них администратор.
       *[other] Компьютером пользуются { $n } человека. Один из них администратор.
    }

# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
        [one] Компьютером пользуется { $n } человек. Администраторов: { $a }.
        [few] Компьютером пользуются { $n } человека. Администраторов: { $a }.
        [many] Компьютером пользуются { $n } человек. Администраторов: { $a }.
       *[other] Компьютером пользуются { $n } человека. Администраторов: { $a }.
    }

# Under a person's name on their card when the card is yours.
settings-users-this-is-you = Сейчас в системе

# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = Имя для входа

# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = Выбрать картинку

# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = Картинки

# Tip of the round button on a person's card that changes their password.
settings-users-change-password = Сменить пароль

# Tip of the round button on a person's card that deletes them and their files.
# SAFETY: needs a human review before it ships
settings-users-delete = Удалить учётную запись и файлы

# Said beside a person once they are deleted.
# SAFETY: needs a human review before it ships
settings-users-deleted = Удалён

# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
# SAFETY: needs a human review before it ships
settings-users-administrator = Администратор

# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = Нельзя убрать права администратора у текущей учётной записи.

# Said beside a person after they are made an administrator.
settings-users-admin-now = Теперь администратор

# Said beside a person after they stop being an administrator.
# SAFETY: needs a human review before it ships
settings-users-admin-no-longer = Больше не администратор

# Typing box in the change password form, for your own current password.
# SAFETY: needs a human review before it ships
settings-users-current-password = Текущий пароль

# Typing box in the change password form for the new password.
# SAFETY: needs a human review before it ships
settings-users-new-password = Новый пароль

# Typing box in the change password form where the new password is typed again.
settings-users-again = Повтор пароля

# Button in the change password form that saves the new password.
settings-users-save = Сохранить

# Spoken name of the Save button in the change password form.
settings-users-save-new = Сохранить пароль

# Tip of the button that closes a form on the Users page without saving.
# SAFETY: needs a human review before it ships
settings-users-cancel = Отмена

# Red words in the change password form when your current password was left empty.
settings-users-need-current = Введите также текущий пароль, чтобы сохранённые пароли продолжали работать.

# Red words in the change password form when the new password is too short.
# SAFETY: needs a human review before it ships
settings-users-at-least-8 = Не менее 8 символов.

# Red words in the change password form when the two new passwords differ.
settings-users-no-match = Пароли не совпадают.

# Said beside a person once their password is changed.
# SAFETY: needs a human review before it ships
settings-users-password-changed = Пароль изменён

# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = Пароль изменён, но сохранённые пароли всё ещё используют старый.

# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = Выберите изображение PNG, JPG или WebP.

# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = Не удалось изменить картинку. Повторите попытку.

# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = Картинка видна на экране входа, но Trindle не удалось передать её другим программам.

# Heading of the form for adding a person.
settings-users-add-someone = Добавить пользователя

# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = Новая учётная запись

# Typing box in the Add someone form for the person's full name.
settings-users-full-name = Полное имя

# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = Имя для входа, строчными буквами

# Typing box in the Add someone form for the first password.
# SAFETY: needs a human review before it ships
settings-users-password = Пароль

# Tip of the button that adds the new person.
settings-users-add-this = Добавить человека

# Red words when the login name typed is not allowed.
settings-users-login-rules = Имя для входа состоит из строчных букв и цифр и начинается с буквы.

# Red words when the new person's password is too short.
# SAFETY: needs a human review before it ships
settings-users-password-8 = Пароль должен быть не короче 8 символов.

# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = «{ $name }» уже существует.

# Heading of the Saved logins card.
# SAFETY: needs a human review before it ships
settings-users-saved-logins = Сохранённые пароли

# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
# SAFETY: needs a human review before it ships
settings-users-kept-trindle = В связке ключей Trindle

# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
# SAFETY: needs a human review before it ships
settings-users-kept-gnome = В связке ключей GNOME

# Under the heading when the logins are still kept by GNOME's keyring.
# SAFETY: needs a human review before it ships
settings-users-could-not-move = Trindle не смог перенести их при входе.

# Tip of the button that moves saved logins to Trindle's keyring.
# SAFETY: needs a human review before it ships
settings-users-move-keyring = Перенести в связку ключей Trindle

# Typing box for your password in the form for moving saved logins.
settings-users-your-password = Пароль входа

# Tip of the button that starts moving the saved logins.
# SAFETY: needs a human review before it ships
settings-users-go-ahead = Перенести сейчас

# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
# SAFETY: needs a human review before it ships
settings-users-password-for = Пароль для «{ $name }»

# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = Введите пароль входа.

# Said beside the Saved logins line while they are copied.
settings-users-copying = Копирование сохранённых паролей…

# Said beside the Saved logins line when the copy is done: how many logins were copied.
# SAFETY: needs a human review before it ships
settings-users-copied = Скопировано: { $n }

# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
# SAFETY: needs a human review before it ships
settings-users-nothing-moved =
    { $n ->
        [one] Пока ничего не перенесено. Введите пароль для «{ $names }».
        [few] Пока ничего не перенесено. Введите пароли для «{ $names }».
        [many] Пока ничего не перенесено. Введите пароли для «{ $names }».
       *[other] Пока ничего не перенесено. Введите пароли для «{ $names }».
    }

# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = Не удалось завершить. Повторите попытку.

# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = Проверяем учётные записи…

# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = Люди

# Under the Administrator line of the placeholder card.
settings-users-looking = Загрузка…

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = Отпечатки пальцев

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = Добавить отпечаток

# Name of the list for choosing which finger to add.
settings-users-fingers-which = Палец

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = Добавить палец

# Name of the button that stops adding a finger.
settings-users-fingers-stop = Остановить добавление

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = Убрать отпечаток

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = Касаний: { $done } из { $all }

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = Проведений: { $done } из { $all }

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = Приложите, уберите, повторите

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = Проведите пальцем по сканеру

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = Сканер не смог считать отпечаток. Приложите палец снова.

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = Сканер не смог считать отпечаток. Проведите пальцем снова.

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = Ожидание пароля. Пока не прикасайтесь к сканеру.

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = Ожидание телефона, затем пароля. Пока не прикасайтесь к сканеру.

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = Не удалось считать. Приложите снова, прижимая чуть сильнее и не двигая пальцем.

# While adding: a swipe was too short.
settings-users-fingers-retry-short = Слишком короткое движение. Проведите снова, по всей длине.

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = Палец не по центру. Приложите снова серединой на центр.

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = Уберите палец и приложите снова.

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = Этот палец уже сохранён в сканере, возможно другой системой, и здесь его показать нельзя. Попробуйте другой палец.

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = Достигнуто максимальное число отпечатков пальцев.

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = Сканер был отключён.

# Red words when another program is using the reader.
settings-users-fingers-busy = Сканер используется другой программой. Повторите попытку через минуту.

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = Ничего не добавлено. Пароль не введён.

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = Касание долго не обнаруживалось, поэтому добавление остановлено. Повторите попытку.

# Red words when adding failed for any other reason.
settings-users-fingers-failed = Не удалось добавить отпечаток. Повторите попытку.

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = Не удалось прочитать сохранённые отпечатки. Повторите попытку.

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = Не удалось удалить отпечаток, поэтому он всё ещё разблокирует экран. Повторите попытку.

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = Отпечаток всё ещё сохранён. Пароль не введён.

# The names of the fingers.
settings-users-finger-right-index = Указательный палец правой руки

settings-users-finger-left-index = Указательный палец левой руки

settings-users-finger-right-thumb = Большой палец правой руки

settings-users-finger-left-thumb = Большой палец левой руки

settings-users-finger-right-middle = Средний палец правой руки

settings-users-finger-left-middle = Средний палец левой руки

settings-users-finger-right-ring = Безымянный палец правой руки

settings-users-finger-left-ring = Безымянный палец левой руки

settings-users-finger-right-little = Мизинец правой руки

settings-users-finger-left-little = Мизинец левой руки

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = Входить автоматически

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = Связка ключей остаётся заблокированной

# Said beside a person after automatic login is turned on.
settings-users-auto-now = Входит автоматически

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = Запрашивает пароль
