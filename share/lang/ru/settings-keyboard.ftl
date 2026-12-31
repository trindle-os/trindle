# machine translated (Russian), not yet reviewed by a person.

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = Клавиатура и мышь

# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = раскладка язык ввод набор caps lock экранная клавиатура кнопка кольцо мышь тачпад сенсорная панель указатель скорость касание щелчок прокрутка колесо медленнее быстрее естественная левша модуль плагин сочетания клавиши переназначить заменить поменять ctrl escape super alt mac боковые кнопки нажатие удержание созданные программами keyd

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = Ввод: { $layout }.

# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = Alt и Shift переключают на: { $layout }.

# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Caps Lock ничего не делает.

# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Caps Lock работает как { $key }.

# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = второй Ctrl

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Backspace

# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = Список раскладок клавиатуры отсутствует.

# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = Клавиатура

# Heading of the line in that card.
settings-keyboard-no-list-heading = Список раскладок клавиатуры недоступен

# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = Чтобы установить его, выполните: sudo apt install xkb-data

# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
        [one] Изменена { $n } клавиша или кнопка.
        [few] Изменены { $n } клавиши и кнопки.
        [many] Изменено { $n } клавиш и кнопок.
       *[other] Изменено { $n } клавиши и кнопки.
    }

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = Раскладка

# Heading of the layout line, and the name of its list.
settings-keyboard-layout = Раскладка

# Heading of the variant line, and the name of its list.
settings-keyboard-variant = Вариант

# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = Стандартный

# First choice in the list of second layouts: no second layout.
settings-keyboard-none = Нет

# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = Переключать на

# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = Сейчас используется

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Caps Lock

# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = Второй Ctrl

# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape

# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Backspace

# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = Ничего

# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = Клавиша Caps Lock

# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = Кнопка клавиатуры в кольце
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = Кнопка клавиатуры в панели

# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = Другие клавиши

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = Программа не может это изменить.

# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = Нажмите клавишу или кнопку мыши, которую нужно изменить.

# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = Клавиша не нажата, поэтому ничего не добавлено.

# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = Введите клавишу, которую нужно использовать вместо неё, например Escape или Ctrl+C, или введите Ничего.

# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = Trindle не удалось определить, какая это клавиша. Выберите клавишу из списка.

# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = Все клавиатуры и мыши

# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = Заменено изменением ниже

# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = Изменить { $key } на устройстве

# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = Заменить { $key } на

# Name of the bin button that takes a change away.
settings-keyboard-take-away = Убрать изменение

# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = Строка { $n } пропущена: { $why }

# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = Не удалось прочитать изменённые клавиши

# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = Клавиши работают как обычно, пока Trindle не сможет прочитать изменения. { $why }

# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = Клавиша или кнопка

# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = Нажмите клавишу или кнопку

# Heading of the line for changing a key or button.
settings-keyboard-keys-add = Изменить клавишу

# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = Изменение для { $key } уже есть.

# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = Клавиши и кнопки

# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = Любая клавиша или кнопка мыши может делать что-то другое. Она может стать другой клавишей или кнопкой, сочетанием клавиш, например Ctrl+C, или клавишами по очереди, например H, I. Она также может не делать ничего или делать одно при нажатии и другое при удержании, например Escape при нажатии и Ctrl при удержании. Работает везде, начиная с экрана входа. Ctrl, Alt и клавиша F всегда открывают текстовую консоль, и команда trindle-settings --keys default, введённая там, возвращает все клавиши обратно.

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = Поменять местами Ctrl и Caps Lock

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Caps Lock: Escape при нажатии, Ctrl при удержании

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = Поменять местами Escape и Caps Lock

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = Поменять местами Alt и Super, как на клавиатуре Mac

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = Боковые кнопки мыши копируют и вставляют

# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
settings-keyboard-made-switch = Доверять { $name }

# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = Пока нет

# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = Устройства, созданные программами

# Words behind the i of that card.
settings-keyboard-made-about = Средства переназначения клавиш и игровые лаунчеры могут создавать собственную клавиатуру или мышь. Их клавиши и щелчки могут печатать и играть, но не могут нажимать защищённые кнопки, например «Выключить» или «Разрешить», и отвечать на вопрос, предназначенный для человека за компьютером. Включите устройство, чтобы оно могло нажимать и защищённые кнопки. На вопросы, требующие пароль или согласие с телефона, по-прежнему принимается ввод только с собственной клавиатуры, мыши или тачпада компьютера, проводных или Bluetooth.

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = Контроллер { $vendor }:{ $product }

# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $name } на { $title }

# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = Действия: { $title }

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = Поменять местами A и B

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = Поменять местами X и Y

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = Инвертировать правый стик

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = Сочетания клавиш плагинов

# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } не используется: { $why }

# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = Клавиши для: { $label }

# Title of the mouse card.
settings-keyboard-mouse-title = Мышь

# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = Скорость указателя

# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = Скорость прокрутки

# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = Естественная прокрутка

# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = Режим левши

# Heading and switch name for the clicking helper.
settings-keyboard-clicker = Помощь при щелчках

# Title of the touchpad card.
settings-keyboard-touchpad-title = Тачпад

# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = Касание вместо щелчка
settings-keyboard-tap-drag = Перетаскивание после касания

# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = Отключать при наборе

# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = Медленнее

# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = Обычная

# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = Быстрее

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = USB-порты

# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } Trindle также не удалось отменить изменение: { $undo }
settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = Минус
settings-keyboard-key-equals = Равно
settings-keyboard-key-backspace = Backspace
settings-keyboard-key-tab = Tab
settings-keyboard-key-left-bracket = Левая скобка
settings-keyboard-key-right-bracket = Правая скобка
settings-keyboard-key-enter = Enter
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = Точка с запятой
settings-keyboard-key-apostrophe = Апостроф
settings-keyboard-key-grave = Гравис
settings-keyboard-key-shift = Shift
settings-keyboard-key-backslash = Обратная косая черта
settings-keyboard-key-comma = Запятая
settings-keyboard-key-full-stop = Точка
settings-keyboard-key-slash = Косая черта
settings-keyboard-key-right-shift = Правый Shift
settings-keyboard-key-keypad-star = Звёздочка (цифровой блок)
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = Пробел
settings-keyboard-key-caps-lock = Caps Lock
settings-keyboard-key-num-lock = Num Lock
settings-keyboard-key-scroll-lock = Scroll Lock
settings-keyboard-key-keypad-minus = Минус (цифровой блок)
settings-keyboard-key-keypad-plus = Плюс (цифровой блок)
settings-keyboard-key-keypad-full-stop = Точка (цифровой блок)
settings-keyboard-key-extra-backslash = Вторая обратная косая черта
settings-keyboard-key-keypad-enter = Enter (цифровой блок)
settings-keyboard-key-right-ctrl = Правый Ctrl
settings-keyboard-key-keypad-slash = Косая черта (цифровой блок)
settings-keyboard-key-print-screen = Print Screen
settings-keyboard-key-right-alt = Правый Alt
settings-keyboard-key-home = Home
settings-keyboard-key-up = Стрелка вверх
settings-keyboard-key-page-up = Page Up
settings-keyboard-key-left = Стрелка влево
settings-keyboard-key-right = Стрелка вправо
settings-keyboard-key-end = End
settings-keyboard-key-down = Стрелка вниз
settings-keyboard-key-page-down = Page Down
settings-keyboard-key-insert = Insert
settings-keyboard-key-delete = Delete
settings-keyboard-key-mute = Без звука
settings-keyboard-key-volume-down = Уменьшение громкости
settings-keyboard-key-volume-up = Увеличение громкости
settings-keyboard-key-power = Питание
settings-keyboard-key-keypad-equals = Равно (цифровой блок)
settings-keyboard-key-pause = Pause
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = Правый Super
settings-keyboard-key-menu = Menu
settings-keyboard-key-stop = Стоп
settings-keyboard-key-undo = Отменить
settings-keyboard-key-copy = Копировать
settings-keyboard-key-paste = Вставить
settings-keyboard-key-find = Найти
settings-keyboard-key-cut = Вырезать
settings-keyboard-key-help = Справка
settings-keyboard-key-calculator = Калькулятор
settings-keyboard-key-sleep = Сон
settings-keyboard-key-mail = Почта
settings-keyboard-key-back = Назад
settings-keyboard-key-forward = Вперёд
settings-keyboard-key-next-track = Следующий трек
settings-keyboard-key-play-pause = Воспроизведение или пауза
settings-keyboard-key-previous-track = Предыдущий трек
settings-keyboard-key-stop-playing = Остановить воспроизведение
settings-keyboard-key-home-page = Домашняя страница
settings-keyboard-key-brightness-down = Уменьшение яркости
settings-keyboard-key-brightness-up = Увеличение яркости
settings-keyboard-key-left-click = Левый щелчок
settings-keyboard-key-right-click = Правый щелчок
settings-keyboard-key-middle-click = Средний щелчок
settings-keyboard-key-back-button = Кнопка «Назад»
settings-keyboard-key-forward-button = Кнопка «Вперёд»
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = { $digit } (цифровой блок)
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = Кнопка { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = Клавиша { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = { $tap } при нажатии, { $hold } при удержании
# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = Снимки экрана, отчёты и быстрые клавиши

# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = Сделать снимок экрана

# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = Показать быстрые клавиши

# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = Сделать снимок экрана сейчас

# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = Показать список сейчас

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = Перезапуск рабочего стола

# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = Перезапустить кольцо и вспомогательные программы
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = Перезапустить панель и вспомогательные программы

# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = Перезапустить всё

# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = Клавиши для «{ $label }»

# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = Перезапустить сейчас, не закрывая окна

# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = Спросить, затем перезапустить всё

# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = Перезапущено

# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = { $keys } уже используется другой быстрой клавишей.

# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = Не удалось сохранить. { $why }

# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = Сообщить о проблеме или оставить отзыв

# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = Сообщить о проблеме или оставить отзыв сейчас

# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = Не удалось сохранить изменение, потому что не удалось прочитать изменённые клавиши. Ничего не изменено.
