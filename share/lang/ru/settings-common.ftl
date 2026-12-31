# machine translated (Russian), not yet reviewed by a person.

# Said beside a line once its change is saved.
settings-common-saved = Сохранено

# Said beside a button that worked, when nothing more is known.
settings-common-done = Готово

# Words that only say "that worked", in lower case and separated by bars. A line saying one of them under a control that has already moved is left out, as the glow says it. Translate each word, and keep the bars.
settings-common-quiet-words = сохранено|готово|используется сейчас|изменено|задано|принято|добавлено|освобождено|удалено|сохранено|установлено|обновлено|присоединено|скопировано|по умолчанию сейчас|воспроизведено|отправлено|подключено|подключается|включено|выключено|останавливается на 80%|заряжается до полной|запускается при входе|сохранено, но не запускается|актуально

# Said beside a button that failed, when nothing more is known.
settings-common-not-done = Не получилось

# Tip of the information button at the top of every Settings page.
settings-common-about-page = О странице

# Tip of the information button on a card: { $name } is the card's heading as it is written.
settings-common-about-card = О разделе «{ $name }»

# Heading of the question when a name is already taken: { $name } is the name.
settings-common-already-there = «{ $name }» уже существует

# Under the question when more of the same kind wait: how many more.
settings-common-same-for-rest-more =
    { $n ->
        [one] Применить к остальным (ещё { $n })
        [few] Применить к остальным (ещё { $n })
        [many] Применить к остальным (ещё { $n })
       *[other] Применить к остальным (ещё { $n })
    }

# Label of the switch that answers the same way for all that wait.
settings-common-same-for-rest = Применить к остальным

# Tip of the button that keeps the one already there.
settings-common-skip = Оставить существующее

# Button that replaces the one already there.
# SAFETY: needs a human review before it ships
settings-common-replace = Заменить

# Spoken name of the Replace button.
# SAFETY: needs a human review before it ships
settings-common-replace-spoken = Заменить существующее новым

# Heading of the line that shows the new one, in the question about a name already taken.
settings-common-being-brought = Новое

# Heading of the line that shows the one already there.
settings-common-already-line = Тот, который уже есть

# Heading of the line with the Skip and Replace buttons.
# SAFETY: needs a human review before it ships
settings-common-replace-question = Заменить то, что уже есть?

# At the foot of the window while a change is on trial: how many seconds are left.
settings-common-goes-back =
    { $left ->
        [one] Отмена через { $left } секунду.
        [few] Отмена через { $left } секунды.
        [many] Отмена через { $left } секунд.
       *[other] Отмена через { $left } секунды.
    }

# At the foot of the window while a change is on trial: the seconds left, then { $more } such as what Escape does.
settings-common-goes-back-more =
    { $left ->
        [one] Отмена через { $left } секунду. { $more }
        [few] Отмена через { $left } секунды. { $more }
        [many] Отмена через { $left } секунд. { $more }
       *[other] Отмена через { $left } секунды. { $more }
    }

# Button at the foot of the window that undoes the change on trial.
settings-common-go-back-now = Отменить сейчас

# Button at the foot of the window that keeps the change on trial.
settings-common-keep = Оставить

# Heading of the line shown when a page needs a program that is not installed: { $what } is its name.
settings-common-not-available = «{ $what }» недоступно

# Under that heading: { $package } is the name of the package to install.
settings-common-install-with = Чтобы установить, выполните: sudo apt install { $package }

# Red words when a web page could not be opened.
settings-common-no-browser = Trindle не удалось открыть веб-страницу, потому что не получилось запустить браузер.

# Red words when one of Trindle's programs could not be opened: { $name } is its name.
settings-common-could-not-open = Не удалось открыть «{ $name }».

# Red words when a change could not be kept and nothing more is known.
settings-common-not-saved = Не удалось сохранить.

# Red words when an action needs the system's message bus and there is none.
settings-common-no-system-bus = Trindle не смогла это сделать, потому что часть системы не отвечает. Перезагрузите компьютер и попробуйте снова.

# Red words when an action needs this login's message bus and there is none.
settings-common-no-session-bus = Не удалось выполнить действие, потому что часть сеанса не отвечает. Выйдите и войдите снова, затем повторите попытку.

# Red words when the window for choosing a file or folder could not be opened.
settings-common-no-chooser = Trindle не удалось открыть окно выбора файла или папки. Выйдите и войдите снова, затем повторите.

# Cause given in red words after an action failed: the disk is full.
settings-common-why-full = Диск заполнен.

# Cause given in red words after an action failed: the disk is read only.
settings-common-why-read-only = Trindle сейчас не может записывать на диск.

# Cause given in red words after an action failed: the part of the system that does it is not running.
settings-common-why-not-running = Служба, которая это выполняет, не запущена.

# Cause given in red words after an action failed: no answer in time.
settings-common-why-slow = Ответ занял слишком много времени. Попробуйте ещё раз.

# Cause given in red words after an action failed: the password was not given.
# SAFETY: needs a human review before it ships
settings-common-why-password = Пароль не введён.

# Cause given in red words after an action failed: the account is not allowed.
settings-common-why-not-allowed = У учётной записи нет на это прав.

# Cause given in red words after an action failed: something needed is missing.
settings-common-why-missing = На компьютере не хватает чего-то необходимого.

# Red words after an action failed: { $could_not } is what could not be done and { $cause } why.
settings-common-why-then = { $could_not } { $cause }

# A list of names ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-and = { $rest } и { $last }

# Word drawn in the middle of that picture.
settings-common-ring-name = Кольцо
# Word drawn in the middle of that picture.
# Shown instead of settings-common-ring-name when the desktop has the bar.
settings-common-ring-name-bar = Панель

# Red words under the charge limit switch when the laptop's firmware door could not be opened; { $error } is the system's reason.
charge-no-firmware-door = Trindle не удалось связаться с управлением зарядкой ноутбука: { $error }

# Red words under the charge limit switch when the laptop's firmware refused the limit.
charge-firmware-refused = Ноутбук не принял ограничение зарядки.

# Red words under the charge limit switch on a computer that cannot stop charging early.
charge-not-allowed = Компьютер не позволяет прекращать зарядку раньше времени.

# Red words under the charge limit switch when a battery setting file could not be written; { $path } is the file and { $error } the system's reason.
charge-could-not-set = Не удалось записать { $path }: { $error }

# Heading of the note, shown by the welcome window and the ring, to someone trying Trindle in a virtual machine.
graphics-vm-title = Виртуальная машина

# Note to someone in a virtual machine that has 3D graphics; { $machine } is the machine's name.
graphics-vm-body-fast = Trindle работает в { $machine }. Там она работает хорошо, но виртуальная машина никогда не бывает такой быстрой и плавной, как настоящий компьютер. Оценивайте скорость на настоящем оборудовании.

# Note to someone in a virtual machine without 3D graphics; { $machine } is the machine's name.
graphics-vm-body-slow = Trindle работает в { $machine } без 3D-графики. Процессор рисует всё, что обычно рисует графический чип, поэтому окна, видео и веб-страницы работают медленнее, чем на настоящем компьютере, а Trindle отключает анимацию. Если основной компьютер это позволяет, включите 3D-ускорение в настройках экрана виртуальной машины. Это сильно помогает. На настоящем компьютере такой проблемы нет.
# Short note for the notification card, which cuts long words; { $machine } is the machine's name.
graphics-vm-notice-fast = Работает в { $machine }. Виртуальная машина медленнее настоящего компьютера. Оценивайте скорость на настоящем оборудовании.
graphics-vm-notice-slow = Работает в { $machine } без 3D-графики, поэтому медленнее. Включите 3D-ускорение в настройках экрана виртуальной машины.

# A list of choices ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-or = { $rest } или { $last }
settings-common-desktop-only = Откройте с рабочего стола, чтобы изменить
