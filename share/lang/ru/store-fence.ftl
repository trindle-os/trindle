# machine translated (Russian), not yet reviewed by a person.

# Red words under the box that names a program for the fence when the name cannot be used.
store-fence-bad-name = Trindle не может использовать такое имя программы.

# Red words when a fence setting could not be written to its file.
store-fence-not-saved = Не удалось сохранить.

# Red words when the folder chosen to share does not exist.
# SAFETY: needs a human review before it ships
store-fence-no-folder = Выберите папку, которая существует.

# Red words when the whole home folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-whole-home = Домашняя папка целиком остаётся закрытой.

# Red words when a folder that holds the home folder is chosen to share.
store-fence-holds-home = Папка содержит домашнюю папку, поэтому остаётся закрытой.

# Red words when a folder outside the home folder is chosen to share.
store-fence-outside-home = Открыть доступ можно только к папкам внутри домашней папки.

# Red words when a hidden folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-hidden = Скрытые папки всегда остаются закрытыми.

# Red words when a folder that keeps passwords or mail is chosen to share.
store-fence-passwords = В папке хранятся пароли или почта, поэтому она остаётся закрытой.

# Red words when a program has no folder of settings of its own to use.
store-fence-no-settings = Для этой программы нет папки настроек.

# Red words under the box that names a site AI programs may reach, when the name is not one.
# SAFETY: needs a human review before it ships
store-fence-bad-site = Введите имя сайта, например api.example.com, или *.example.com для всех сайтов с таким именем.

# Red words under the box that names a computer AI programs may reach by ssh, when the name is not one.
# SAFETY: needs a human review before it ships
store-fence-bad-computer = Введите имя компьютера, например nas.local.

# Red words under the box of settings for AI programs, when a line is not NAME=value.
store-fence-bad-env = Записывайте каждую в виде NAME=value.

# Red words under the box of settings for AI programs, when a name has no capitals.
store-fence-bad-env-capitals = Записывайте каждую в виде NAME=value, заглавными буквами.

# Words above the question when an AI program asks to use a folder.
store-fence-ask-share = Программа ИИ просит доступ к папке. Сейчас она её не видит.

# Words above the question when an AI program asks to run something as the administrator.
store-fence-ask-admin = Программа ИИ просит запустить команду от имени администратора. Команда запустится вне ограждения и сможет видеть всё, что доступно учётной записи.

# Small heading of the window that asks about an AI program.
store-fence-ai-program = Программа ИИ

# Words beside the switch that lets an AI program only read a folder, and the switch's spoken name.
store-fence-read-only = Только чтение

# Note under the question about a folder.
store-fence-sees-next = Программа увидит папку при следующем запуске.

# Tip of the round button that refuses a folder.
# SAFETY: needs a human review before it ships
store-fence-no = Отмена

# Tip of the round button that shares a folder until the session ends.
store-fence-share-session = Открыть на сеанс

# Main button that shares a folder for good.
# SAFETY: needs a human review before it ships
store-fence-share-always = Всегда открывать доступ

# Tip of the round button that refuses to run something as the administrator.
# SAFETY: needs a human review before it ships
store-fence-dont-allow = Не разрешать

# Main button that lets something run as the administrator.
# SAFETY: needs a human review before it ships
store-fence-allow = Разрешить

# Said to an AI program: the command it asked to run as administrator is too long to show in full.
store-fence-ask-too-long = Эта команда слишком длинная, чтобы показать её целиком, поэтому Trindle её не запустил.

# Said to an AI program: another request is waiting for the person to answer.
store-fence-ask-busy = Другой запрос уже ждёт ответа.

# Said to an AI program: the person did not allow its command.
store-fence-ask-refused = Запрос не разрешён.

# Said to an AI program that asked for a program the fence does not offer. { $name } is its name.
store-fence-not-here = { $name } недоступна внутри ограждения.

# Said to an AI program: the command it asked for could not be started outside the fence.
store-fence-not-started = Trindle не удалось запустить её вне ограждения.

# Said to an AI program that asked to share a folder without giving its full path.
store-fence-share-path = Укажите полный путь к папке.

# Said to an AI program: the person did not share the folder it asked for.
store-fence-share-refused = Доступ к папке не открыт.

# Said to an AI program: the folder it asked for is shared.
store-fence-shared = Доступ открыт. Папка появится при следующем запуске программы.

# Said to an AI program that asked for ssh without naming a computer.
store-fence-ssh-name = Укажите, к какому компьютеру подключиться.

# Said to an AI program that asked for ssh to a name that is not a computer ssh may reach from the fence.
store-fence-ssh-bad = Программы ИИ в ограждении не могут подключиться к этому компьютеру по ssh.

# Said to an AI program: the ssh key for AI programs could not be made. { $why } is the reason.
store-fence-key-failed = Trindle не удалось создать ключ для программ ИИ: { $why }

# Said to an AI program that asked to run something as administrator without naming a command.
store-fence-sudo-name = Укажите команду для запуска.

# Printed by a stand-in command inside the fence when the fence cannot reach the outside. { $name } is the command.
store-fence-stand-in-gone = { $name } недоступна.

# Printed by a stand-in command inside the fence for a command it does not offer. { $name } is the command.
store-fence-stand-in-outside = { $name } недоступна внутри ограждения. Попросите запустить её снаружи.

# Printed by a stand-in command inside the fence when its line to the outside is missing. { $name } is the command.
store-fence-stand-in-line = { $name }: Trindle не удалось связаться с ограждением, чтобы отправить запрос.

# Printed by a stand-in command inside the fence when its request could not be sent. { $name } is the command.
store-fence-stand-in-unsent = { $name }: запрос не отправлен.

# Printed when the kernel refused the fence's file limits. { $why } is the kernel's reason.
store-fence-landlock = Ограждению не удалось закрыть свои папки: { $why }

# Printed when the fence could not start. { $why } is the reason.
store-fence-start-sockets = Ограждение не запустилось: { $why }.

# Printed when the fence could not make a private home. { $path } is the folder, { $why } the reason.
store-fence-start-home = Ограждение не запустилось: { $path }: { $why }

# Printed when an AI program starts in a folder it cannot see.
store-fence-private = Папки закрыты от программ ИИ. Чтобы программа могла работать в папке, откройте к ней доступ в «Настройках», в разделе «Программы ИИ».

# Printed when the fence could not start because its system call filter could not be made.
store-fence-start-filter = Ограждение не запустилось, потому что Trindle не удалось создать его защитный фильтр.

# Printed when the fence could not start because its network limit could not be set up.
store-fence-start-net = Ограждение не запустилось: не удалось настроить ограничение сети.

# Printed when the fence could not start because bubblewrap would not run. { $why } is the reason.
store-fence-start-bwrap = Ограждение не запустилось, потому что не удалось запустить bubblewrap: { $why }

# Printed when the program asked for is not found outside the fence. { $name } is its name.
store-fence-not-found = { $name } нет на компьютере вне ограждения.
# Printed when the fence could not start because the kernel is too old.
store-fence-kernel-old = ядро старее Linux 6.12
# Reply to an AI program whose request header is too long.
store-fence-head-long = Заголовок запроса слишком длинный.
# Reply to an AI program that asks for anything but a secure connection.
store-fence-https-only = Ограждение разрешает только защищённые (https) подключения к хостам из списка.
# Reply to an AI program whose host and port cannot be read.
store-fence-bad-target = Недопустимые хост и порт.
# Reply to an AI program asking for a host that is not on the list. { $host } is the host.
store-fence-host-refused = { $host } нет в списке разрешённых хостов. Добавьте его в «Настройках», «Программы ИИ».
# Reply to an AI program when a listed host cannot be reached. { $host } is the host.
store-fence-host-unreachable = Trindle не удалось подключиться к { $host }.
# Reply to an AI program using an ssh option the fence does not allow. { $name } is the option.
store-fence-ssh-option = Параметр ssh { $name } не разрешён в ограждении.
# Reply to an AI program using an ssh flag with no value. { $flag } is the letter.
store-fence-ssh-needs-value = Флагу ssh -{ $flag } нужно значение.
# Reply to an AI program using an ssh flag with a value that is not allowed.
store-fence-ssh-flag-value = Флаг ssh -{ $flag } { $value } не разрешён в ограждении.
# Reply to an AI program using an ssh flag that is not allowed. { $flag } is the letter.
store-fence-ssh-flag = Флаг ssh -{ $flag } не разрешён в ограждении.
# Reply to an AI program asking ssh to reach a computer that is not on the list.
store-fence-ssh-host-refused = { $host } нет в списке разрешённых компьютеров. Добавьте его в «Настройках», «Программы ИИ».
# Reply to an AI program using a sudo option the fence does not allow. { $kind } is the command, { $option } the option.
store-fence-sudo-option = { $kind } { $option } недоступно в ограждении.

# Printed once for each shared folder that is gone, or has a link on the way, when an AI program starts.
store-fence-share-left-out = Общую папку не удалось открыть безопасно, поэтому она не подключена.
