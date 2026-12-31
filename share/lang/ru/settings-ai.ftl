# machine translated (Russian), not yet reviewed by a person.

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = Программы ИИ

# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ии программы claude codex cursor gemini aider агент изоляция песочница личные папки доступ ssh ключи токен sudo

# Headline of the AI programs page.
settings-ai-note = Изоляция держит программы ИИ подальше от личных файлов. Например, она не даёт обманутой программе собрать банковские выписки и отправить их наружу. Защита ограничена и не даёт гарантии. Что-то всё же может пройти, если программа настойчива, в программном обеспечении компьютера есть ошибка, одобрен запрос или открыт общий доступ к папке.

# Red words when a change to the fence could not be made.
settings-ai-not-changed = Не удалось изменить настройку. Повторите попытку.

# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = Сохранено

# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = Выбор папки для общего доступа

# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = Не удалось создать ключ. Повторите попытку.

# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = Только сайты из списка

# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = Убрать сайт

# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com

# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = Добавить сайт

# Heading of the line for adding a site.
settings-ai-add-site = Добавить сайт

# Heading of the card that limits the network of AI programs.
settings-ai-network = Сеть

# Help text of the Network card (the information button).
settings-ai-network-about = Когда выключено, программы ИИ пользуются сетью как обычно. Когда включено, они обращаются только к сайтам ниже по https, а у изоляции нет собственной сети. Инструменты программы должны использовать выданные им настройки прокси. Добавьте сайт службы ИИ и любой источник пакетов, нужный для установки.

# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = Держать в изоляции

# Under the fence switch when it is off.
settings-ai-fence-off = Изоляция выключена. Программы ИИ теперь видят всё, что видит пользователь.

# Heading of the card with the fence switch.
settings-ai-the-fence = Изоляция

# Help text of The fence card (the information button).
settings-ai-fence-about = Программы ИИ по-прежнему могут пользоваться системой. Вместо домашней папки у них пустая личная папка, которая сохраняется между запусками. В ней появляются только общие папки. Другие программы, сеанс, ключи и пароли им не видны. Программа, запущенная иначе, не по имени из списка, не изолирована.

# Label of the switch that fences one AI program: its name is { $name }.
# SAFETY: needs a human review before it ships
settings-ai-fence-name = Изолировать { $name }

# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = Убрать { $name }

# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = Использовать существующую папку для { $name }

# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = Использовать существующую папку

# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude

# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = Добавить программу

# Help text of the AI programs card (the information button).
settings-ai-programs-about = Программы запускаются внутри изоляции. Если «Использовать существующую папку» выключено, программа начинает с новой личной папки. Каждая программа входит в систему сама, внутри изоляции.

# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = Ничего не открыто

# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = Только чтение

# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = Убрать папку

# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = Только чтение

# Tip of the button that shares a folder, and heading of its line.
# SAFETY: needs a human review before it ships
settings-ai-share-folder = Добавить папку

# Heading of the card listing folders shared with AI programs.
settings-ai-shared = Общие папки

# Help text of the shared folders card (the information button).
settings-ai-shared-about = Другие папки в домашней папке остаются личными. Скрытые папки и папки с ключами, паролями или почтой открыть нельзя никогда. Общая папка становится доступна при следующем запуске программы.

# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = Убрать компьютер

# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local

# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = Добавить компьютер

# Heading of the line for adding a computer.
settings-ai-add-computer = Добавить компьютер

# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = Поместите ключ на каждый компьютер: { $key }

# Tip of the button that makes a key for AI programs.
# SAFETY: needs a human review before it ships
settings-ai-make-key = Создать ключ

# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = Создание ключа

# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = Компьютеры (ssh)

# Help text of the ssh card (the information button).
settings-ai-ssh-about = Внутри изоляции ssh подключается через Trindle, с собственным ключом и только к перечисленным компьютерам. Программы ИИ никогда не видят личные ключи.

# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = Убрать ключ

# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = ИМЯ=значение

# Tip of the button that gives AI programs a key.
settings-ai-give-key = Добавить ключ

# Heading of the line for adding a key.
# SAFETY: needs a human review before it ships
settings-ai-add-key = Добавить ключ

# Heading of the card listing keys given to AI programs.
settings-ai-keys = Ключи

# Help text of the keys card (the information button).
settings-ai-keys-about = Программы ИИ никогда не получают ключи и токены сеанса, только ключи из списка.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = Программы ИИ не установлены
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = Программа не установлена. Проверьте имя.

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Копия Claude

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Сохраняет папки и настройки Claude, а также добавленные папки проектов в один файл с датой в папке резервных копий Claude. Данные для входа не включаются. Claude должен быть закрыт. Файлы, которые будут заменены, сохраняются рядом с новыми.

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = Сохранить копию

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = Восстановить последнюю копию

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = Добавить папку проекта

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = Убрать

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = Выберите папку проекта

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = Выполняется

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = Не удалось завершить. Повторите попытку.

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = Готово. Не включено файлов: { $count }.

# Red words when Claude is running.
settings-ai-backup-running = Claude запущен. Закройте его и повторите попытку.

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = Другая копия сохраняется или восстанавливается. Повторите позже.

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = Нечего сохранять или восстанавливать

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = Эту копию нельзя использовать. Ничего не изменено.

# Red words when there is too much to save.
settings-ai-backup-too-much = Слишком много для сохранения. Уберите часть папок проектов и повторите попытку.

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = Не удалось добавить папку. Выберите другую.
