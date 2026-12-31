# machine translated (Russian), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = Установка { $name }

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Добро пожаловать

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Диск

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Конфиденциальность

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Пароль

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Учётная запись

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Готово

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Установка

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Завершено

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Подготовка

# Red line at the foot when the installer's helper could not be started.
installer-no-start = Не удалось запустить установщик: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = Не удалось прочитать план.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = Не удалось прочитать план: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = Установка остановлена. Больше ничего не записано.

# Name of the round button at the foot that goes back a page.
installer-back = Назад

# Name of the main button at the foot that goes to the next page.
installer-next = Далее

# Name of the main button at the foot of the Ready page that starts the install.
# SAFETY: needs a human review before it ships
installer-install = Установить

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = Перезагрузить сейчас

# Beside the keyboard test box on the first page.
installer-try-keyboard = Проверьте клавиатуру

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Проверка клавиатуры

# Note beside Install after one press, when the second press writes beside another system.
# SAFETY: needs a human review before it ships
installer-arm = Нажмите ещё раз, чтобы установить

# Note beside Install after one press, when the second press erases a whole disk.
# SAFETY: needs a human review before it ships
installer-arm-erase = Нажмите ещё раз, чтобы стереть диск и установить

# Note beside Next on the first page while no language is chosen.
installer-missing-language = Выберите язык
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Выберите язык Trindle

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Выберите клавиатуру

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Задайте часовой пояс

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Выберите диск

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Заново читаем накопители

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Введите пароль диска дважды

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Введите имя для входа

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Введите имя компьютера

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Введите пароль дважды

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Выберите кольцо или панель

installer-flatpak-no-browser = Веб-браузер не будет установлен

# Title of the first page.
installer-welcome-title = Добро пожаловать в { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Язык
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Язык Trindle

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Клавиатура

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Время

# Under a card's head while nothing has been chosen in its list.
installer-select = Выбрать

# Title of the disk page.
installer-disks-title = Диск для { $name }

# Sentence under the title of the disk page.
installer-disks-help = Всё на выбранном диске будет заменено, если не выбрана установка рядом с тем, что там уже есть.

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle не нашёл достаточно большой диск. Нужно 20 ГБ.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = Стереть весь диск

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Разделить диск с { $what }

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } останется для того, что там сейчас, а { $mine } отводится под Trindle

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = Свободное место

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } и { $last }

# Under a disk's name: what is on it.
installer-disk-has = На нём: { $list }

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = На нём: { $list }, зашифровано

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = На нём зашифрованная система

# Under a disk's name: there is nothing on it.
installer-disk-empty = Пусто

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = На нём есть файлы, но нет системы, которую знает Trindle

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = Файл подкачки, { $gb } ГБ

# Name of the switch that makes a swap file.
installer-swap-switch = Создать файл подкачки

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Установить Flatpak

# The two answers to that card's question.
installer-flatpak-yes = Да
installer-flatpak-no = Нет

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Включена безопасная загрузка (Secure Boot), поэтому гибернация невозможна, но файл подкачки всё равно помогает при нехватке памяти. Он создаётся, только если на диске много места.

# Title of the page about encrypting the disk.
installer-privacy-title = Шифрование диска

# Head of the card with the three choices.
installer-privacy-locked = Блокировка диска

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = Не шифровать

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Шифровать, пароль при запуске

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Шифровать, разблокировка чипом TPM

# Head of the card about the TPM chip.
installer-privacy-about = Чип TPM

# In the card about the chip, on a computer that has one.
installer-privacy-chip = В компьютере есть чип TPM. При первом запуске после установки пароль запрашивается один раз, пока настраивается чип. Дальше диск разблокирует чип. Сохраните пароль: он понадобится, если чип заменят или диск перенесут в другой компьютер.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = В компьютере нет чипа TPM, который может использовать Trindle, поэтому пароль запрашивается при каждом запуске.

# Title of the disk password page.
installer-disk-title = Пароль диска

# Head of the card with the disk password boxes, and the name of the first box.
# SAFETY: needs a human review before it ships
installer-disk-password = Пароль диска

# Name of the round button that makes up a passphrase.
installer-disk-suggest = Предложить парольную фразу

# Label and name of the second box of a password, where it is typed again.
installer-same-again = Повтор пароля

# Red line under the password boxes when the two do not match.
# SAFETY: needs a human review before it ships
installer-mismatch = Пароли не совпадают.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = Бумажная копия

# Words in that card.
installer-disk-write-down-text = Запишите пароль на бумаге и храните в надёжном месте, вдали от компьютера. Без него никто и никогда не откроет диск. Пути назад нет. Парольную фразу из четырёх обычных слов легко набрать и трудно угадать.

# Title of the account page.
installer-you-title = Учётная запись пользователя

# Head of the card with the name boxes.
installer-account = Имена

# Label and name of the box for the person's name.
installer-your-name = Полное имя

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = Иван Иванов
installer-user-name-example = ivan
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = Имя для входа

# Label and name of the box for the computer's name.
installer-host-name = Имя компьютера

# Head of the card with the password boxes.
installer-your-password = Пароль

# Label and name of the first password box.
# SAFETY: needs a human review before it ships
installer-password = Пароль

# Label of the strength meter and the name a screen reader gives it.
installer-strength = Надёжность пароля

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Введите имя для входа.

# Red line under the account boxes: a name is too long.
installer-name-too-long = Это имя слишком длинное.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = Начните с буквы a-z.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Только a-z, 0-9, - и _.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = Это имя уже занято системой.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Задайте имя компьютера.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Используйте только буквы, цифры и -.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Угадывается сразу.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] Угадывается примерно за { $n } минуту.
        [few] Угадывается примерно за { $n } минуты.
        [many] Угадывается примерно за { $n } минут.
       *[other] Угадывается примерно за { $n } минуты.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] Угадывается примерно за { $n } час.
        [few] Угадывается примерно за { $n } часа.
        [many] Угадывается примерно за { $n } часов.
       *[other] Угадывается примерно за { $n } часа.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] Угадывается примерно за { $n } день.
        [few] Угадывается примерно за { $n } дня.
        [many] Угадывается примерно за { $n } дней.
       *[other] Угадывается примерно за { $n } дня.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] На угадывание уйдёт примерно { $n } год.
        [few] На угадывание уйдёт примерно { $n } года.
        [many] На угадывание уйдёт примерно { $n } лет.
       *[other] На угадывание уйдёт примерно { $n } года.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = На угадывание уйдёт больше времени, чем длится вся записанная история.

# Title of the Ready page.
installer-ready-title = Готово к установке

# Head of the card about security updates.
installer-ready-security = Обновления безопасности

# In the card about security updates.
installer-ready-security-text = { $name } каждый день устанавливает исправления безопасности Debian. Отключается в «Настройках», «О компьютере».
installer-ready-notice = Свободное программное обеспечение с открытым кодом под GNU GPL версии 3, без гарантий.

# Sentence under the title when a whole disk will be replaced.
# SAFETY: needs a human review before it ships
installer-ready-replaced = Всё на { $disk } будет заменено.

# Sentence under the title when the install goes beside what is there.
installer-ready-kept = Всё на { $part } сохранится, но сначала сделайте резервную копию. Если во время уменьшения отключится питание, файлы можно потерять.

# Sentence under the title when no disk has been chosen.
installer-ready-none = Диск не выбран

# Name of a row in the list: the whole disk will be used.
# SAFETY: needs a human review before it ships
installer-ready-whole = Весь { $disk }

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-whole-text = Всё на нём будет заменено на { $name }.

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = Рядом с { $part }

# Words of that row.
installer-ready-beside-text = { $part } уменьшится до { $size }, а { $name } установится в освободившееся место.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = Нет диска

# Words of that row.
installer-ready-no-disk-text = Выберите диск.

# Name of a row in the list: the disk will not be encrypted.
# SAFETY: needs a human review before it ships
installer-ready-plain = Не зашифровано

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-plain-text = Любой, кто вынет диск, сможет его прочитать.

# Name of a row in the list: the disk will be encrypted.
# SAFETY: needs a human review before it ships
installer-ready-locked = Зашифровано

# Words of that row when a password is typed at each start.
installer-ready-locked-password = Пароль вводится при каждом запуске.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = Пароль вводится один раз, затем диск разблокирует чип TPM.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Плюс файл подкачки на { $gb } ГБ.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Нужен чип TPM, который может использовать Trindle.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = В компьютере есть чип TPM, он может разблокировать зашифрованный диск.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = В компьютере нет чипа TPM, который может использовать Trindle.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle на языке «{ $trindle }», клавиатура: { $keyboard }, время: { $zone }.

# Title of the page shown while the install runs.
installer-installing-title = Установка { $name }

# Head of the card that holds the short tour.
installer-tour = Краткий обзор

# Title of the last page.
installer-done-title = { $name } установлен

# Head of the card that repeats the warning about the disk password.
installer-done-keep = Пароль диска

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = Диск зашифрован. При первом запуске пароль диска запрашивается один раз, пока настраивается чип, затем диск открывается сам. Запишите пароль на бумаге и храните в надёжном месте, вдали от компьютера. Без него никто и никогда не откроет диск.

# In that card when the password is typed at each start.
installer-keep-password = Диск зашифрован. Если это ещё не сделано, запишите пароль диска на бумаге и храните в надёжном месте, вдали от компьютера. Без него никто и никогда не откроет диск.

# Title of the first slide.
installer-slide-ring = Всё в одном круге
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Всё в одном меню

# Words of the first slide.
installer-slide-ring-text = Переместите указатель к краю экрана и щёлкните, чтобы открыть кольцо. Программы расположены по внешнему краю, а время и переключатели посередине.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Нажмите кнопку на левом краю панели или клавишу Super, чтобы открыть меню. Программы находятся в меню, а рядом с ними ползунки звука и яркости и переключатели.

# Title of the second slide.
installer-slide-snapshots = Отмените неудачное обновление

# Words of the second slide.
installer-slide-snapshots-text = Trindle делает снимок системы до и после каждого изменения программ. Вернуть систему к любому из них можно в «Настройках» или из меню загрузки, если компьютер не запускается.

# Title of the third slide.
installer-slide-apps = Приложения, которые не мешают

# Words of the third slide.
installer-slide-apps-text = Приложения Flathub, приложения самого Debian, AppImage и источники программ в одном месте, с резервными копиями, которые можно перенести на другой компьютер.

# Title of the fourth slide.
installer-slide-yours = Личная настройка

# Words of the fourth slide.
installer-slide-yours-text = Выберите светлую или тёмную тему, звуки и буфер обмена, который помнит скопированное.

# Title of the fifth slide.
installer-slide-small = Небольшой и тихий

# Words of the fifth slide.
installer-slide-small-text = Рабочий стол почти не нагружает память и запускается за несколько секунд, так что старый ноутбук снова ощущается как новый.

# Title of the tour slide about the ring.
installer-tour-ring = Кольцо - это весь рабочий стол

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Щелчок у края экрана открывает кольцо

# Note on the ring picture, at the time.
installer-tour-ring-time = Время и дата посередине

# Note on the ring picture, at the programs.
installer-tour-ring-programs = Программы расположены по внешнему краю

# Note on the ring picture, at the switches.
installer-tour-ring-switches = Переключатели звука, экрана, всех приложений, режима «не засыпать» и выключения

# Title of the tour slide about Settings.
installer-tour-settings = Настройки простыми словами

# Note on the Settings picture, at Network.
installer-tour-settings-network = Подключение к Wi-Fi в разделе «Сеть»

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Светлая или тёмная тема в любой момент

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Двадцать цветов или свой

# Title of the tour slide about Apps.
installer-tour-apps = Приложения для всего остального

# Note on the Apps picture, at the list.
installer-tour-apps-many = Тысячи бесплатных программ из Flathub и Debian

# Note on the Apps picture, at updates.
installer-tour-apps-updates = Обновления для всего, включая сам Trindle

# Title of the tour slide about voice control.
installer-tour-voice = Голосовое управление

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = Голосовое управление находится в «Настройках», в разделе «Кольцо»
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = Голосовое управление находится в «Настройках», в разделе «Панель»

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Один раз нажмите «Добавить голосовое управление». Загрузка занимает около 150 МБ и несколько минут

# Note on the voice picture, about what to say.
installer-tour-voice-say = Затем коснитесь середины кольца и назовите приложение или скажите «громче» либо «настройки Wi-Fi»
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Затем нажмите и удерживайте кнопку меню и назовите приложение или скажите «громче» либо «настройки Wi-Fi»

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = Речь распознаётся на компьютере и никуда не отправляется

# Title of the tour slide about snapshots.
installer-tour-snapshots = Вернитесь к состоянию до изменения

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle делает снимок перед каждым обновлением

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = Если что-то сломается, вернитесь через меню загрузки

# Name of the picture of the ring, and the head of its card.
installer-live-caption = Кольцо, в котором есть всё
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = Панель с её меню

# Head of the card with the three first things to do.
installer-live-begin = Начало работы

# Name of the first thing to do.
installer-live-open = Откройте кольцо
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Откройте меню

# Name of the second thing to do.
installer-live-speak = Голосовое управление

# Name of the third thing to do.
installer-live-tab = Всё в кольце
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = Всё в меню

# The choice of the dark look.
installer-live-dark = Тёмная

# The choice of the light look.
installer-live-light = Светлая

# Name the screen reader gives to the choice between dark and light.
installer-live-look = Светлая или тёмная

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = Сначала осмотреться

# Name of the main button that opens the installer.
installer-live-install = Установить { $name }

# Foot of the install page while room is made on the disk.
installer-step-room = Разметка диска

# Foot of the install page while the disk is prepared.
installer-step-prepare = Подготовка диска

# Foot of the install page while a place is made beside another system.
installer-step-place = Создание разделов для Trindle

# Foot of the install page while the disk is looked at.
installer-step-check = Проверка того, что уже есть на диске

# Foot of the install page while another system is made smaller.
installer-step-smaller = Уменьшение другой системы

# Foot of the install page while the disk is encrypted.
installer-step-lock = Шифрование диска

# Foot of the install page while the TPM chip is set up.
installer-step-chip = Настройка чипа TPM

# Foot of the install page while the system is copied.
installer-step-copy = Копирование Trindle на диск

# Foot of the install page while settings are written.
installer-step-settings = Запись настроек

# Foot of the install page while the person's account is made.
installer-step-account = Создание учётной записи

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Удаляем файлы, нужные только на флешке

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Добавление Flatpak

# Foot of the install page while the start-up files are made.
installer-step-startup = Создание файлов запуска

# Foot of the install page while the boot menu is set up.
installer-step-boot = Настройка меню загрузки

# Foot of the install page while snapshots are set up.
installer-step-snapshots = Настройка снимков

# Foot of the install page at the very end.
installer-step-finishing = Завершение

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = Не удалось запустить { $program }: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } не завершилась. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = Не удалось записать { $path }: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } - это не диск.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } не является диском.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = Диск не выбран.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Trindle не может использовать это имя для входа.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Trindle не может использовать это имя компьютера.

# Red line at the foot: the language cannot be used.
installer-bad-language = Trindle не может использовать этот язык.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Trindle не может использовать эту клавиатуру.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Trindle не может использовать этот часовой пояс.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = В этом имени есть символ, который Trindle не может использовать.

# Red line at the foot: a password has a line break in it.
# SAFETY: needs a human review before it ships
installer-bad-password = В пароле не может быть перевода строки.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = Вторая часть установщика должна запускаться от имени root.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = На диске нет загрузочного раздела для совместного использования, поэтому Trindle нельзя установить рядом с тем, что на нём уже есть.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Не удалось найти новый раздел.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = Не удалось прочитать размер { $part }.

# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle не умеет уменьшать разделы { $fs }.

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle не может уменьшить раздел неизвестного типа.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = Для шифрования диска нужен пароль.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = Пароль из одних цифр длиной от 4 до 12 будет принят за PIN-код.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = Не удалось скопировать систему: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = Не удалось скопировать систему. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = Недостаточно места для файла подкачки.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = Места слишком мало для файла подкачки.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Не удалось прочитать расположение файла подкачки на диске.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Не удалось опознать новые разделы.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = Не удалось задать часовой пояс: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle не удалось установить меню загрузки.

# Name of that button after one press, when a second press goes ahead.
installer-sure = Подтвердить установку

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = Смотрите, что открыто, пользуйтесь буфером обмена и показывайте рабочий стол одной кнопкой

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } это флешка, с которой запущена Trindle.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } используется. Закройте всё, что его использует, и выберите диск снова.

# Said beside how far the install has got, once it has started.
installer-started = Идёт установка

# The button that ends an install under way.
installer-halt = Остановить

# Beside Stop after its first press.
installer-halt-sure = Остановить установку? Прежнее содержимое диска уже стёрто.

# While an install is being stopped.
installer-halting = Остановка

# When Stop could not let go of the disk.
installer-halt-stuck = Не удалось освободить диск. Перезагрузите компьютер и попробуйте снова.

# The copy is done and the person is still answering.
installer-step-waiting = Скопировано. Ожидание ответов.

installer-already-running = Другая программа установки уже запущена.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle нужно не менее 1 GB памяти, а в компьютере меньше.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = Для шифрования диска нужен запуск через UEFI, а компьютер его не использует.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = Windows на { $part } была переведена в гибернацию или выключена с быстрым запуском. Если уменьшить раздел сейчас, можно потерять её файлы. Запустите Windows, выберите «Перезагрузка» и повторите попытку.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle установлен, но снимки настроить не удалось: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle установлен, но не смог добавить снимки в меню загрузки: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = Настроено не всё

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle не удалось придумать парольную фразу. Введите свою.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } не тот диск, который был показан. Выберите диск ещё раз.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = Прошивка 32-разрядная, поэтому Trindle нужен весь диск.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = На { $dev } нет таблицы разделов GPT, поэтому Trindle нельзя установить рядом с тем, что там уже есть.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = Загрузочный раздел на диске слишком мал для совместного использования, поэтому Trindle нельзя установить рядом с тем, что на нём уже есть.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle установлен, но файл подкачки создать не удалось: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindle не удалось опознать { $dev } после настройки.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = Всё на { $disk } будет заменено ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } остановилась, не закончив работу: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = Чип TPM не удалось настроить, поэтому пароль диска запрашивается при каждом запуске компьютера.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle установлен, но на экране пароля диска может быть американская раскладка клавиатуры.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle установлен, но не удалось включить экран входа: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle установлена, но не удалось добавить Flatpak: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak добавлен, но его части останутся после выключения: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle установлен, но пока не будет получать собственные обновления: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle установлен, но ежедневные снимки домашней папки выключены. Включите их в Настройках, в разделе «Снимки».

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle установлен, но не удалось добавить его в список запуска компьютера: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = Не удалось удалить из новой системы учётную запись флешки { $user }.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Меньше памяти компьютера, поэтому гибернация невозможна.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } ГБ, достаточно для гибернации

# In the swap size list: a smaller size.
installer-swap-size = { $gb } ГБ

# Tip of the swap size list.
installer-swap-size-tip = Размер файла подкачки

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Идёт установка Trindle

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle не нашёл подходящий диск. Нужно 20 ГБ. Некоторые ноутбуки скрывают диск: переключите режим накопителя в BIOS на AHCI. Если на нём Windows, сначала настройте Windows для AHCI, иначе она не запустится.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = не удаётся прочитать пакеты Flatpak на флешке

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle установлена, но копия Flatpak с флешки осталась на диске: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Шифровать, разблокировка чипом TPM и PIN-кодом

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = В компьютере есть чип TPM. При первом запуске после установки пароль запрашивается один раз, пока настраивается чип. Дальше чип разблокирует диск, когда вводится PIN-код, и сам блокируется после нескольких неверных PIN-кодов. Сохраните пароль. Он понадобится, если PIN-код забудут, чип заменят или диск перенесут в другой компьютер.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN-код

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = Повторите PIN-код

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = PIN-код должен содержать от 6 до 12 цифр.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = PIN-коды не совпадают.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Введите один и тот же PIN-код дважды

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = Для чипа нужен PIN-код от 6 до 12 цифр.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = Пароль вводится один раз, затем чип TPM разблокирует диск по PIN-коду.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = Диск зашифрован. При первом запуске пароль диска запрашивается один раз, пока настраивается чип, затем чип разблокирует диск по PIN-коду. Запишите пароль на бумаге и храните в надёжном месте, вдали от компьютера. Без него никто и никогда не откроет диск.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = С Flatpak.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Без Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle бета
# Line under the beta heading.
installer-beta-line = Мы будем очень рады вашим отзывам.
# Button in the beta note that opens the report window.
installer-beta-send = Сообщить о проблеме или оставить отзыв
installer-privacy-chip-bios = Нужен запуск через UEFI.
installer-privacy-chip-32 = Нужен запуск через 64-разрядный UEFI.
installer-chip-needs-64 = Чипу TPM нужен запуск через 64-разрядный UEFI, а в компьютере его нет.
