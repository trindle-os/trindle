# machine translated (Russian), not yet reviewed by a person.

# Said under the ring when a radio is switched on by speaking; the radio's name comes first.
voice-radio-on = { $name }: включено

# Said under the ring when a radio is switched off by speaking; the radio's name comes first.
voice-radio-off = { $name }: выключено

# Said under the ring after "brighter" turns the screen up.
voice-brighter = Ярче

# Said under the ring after "dimmer" turns the screen down.
voice-dimmer = Темнее

# Said under the ring when the request is to let the screen rest again.
voice-keep-awake-off = Экран снова может гаснуть

# Said under the ring when the screen is kept awake.
voice-keep-awake-on = Экран не гаснет

# Said under the ring when the request is to look for updates.
voice-updates = Поиск обновлений

# Said under the ring when nothing was heard at all.
voice-nothing-heard = Trindle ничего не расслышал. Нажмите на середину кольца и говорите.
# Said under the ring when nothing was heard at all.
# Shown instead of voice-nothing-heard when the desktop has the bar.
voice-nothing-heard-bar = Trindle ничего не расслышал. Нажмите и удерживайте кнопку меню и говорите.

# Said under the ring when the volume goes up.
voice-louder = Громче

# Said under the ring when the volume goes down.
voice-quieter = Тише

# Said under the ring when the sound is switched back on.
voice-sound-on = Звук включён

# Said under the ring when the sound is muted.
voice-muted = Звук выключен

# Said under the ring when the wallpaper changes to the next one.
voice-next-wallpaper = Следующие обои

# Said under the ring after a screenshot is taken; Pictures is the folder's name.
voice-screenshot-saved = Снимок экрана сохранён в папке «Изображения»

# Said under the ring when the request is to show every app.
voice-all-apps = Все приложения

# Said under the ring before shutting down, which waits for a click to confirm.
# SAFETY: needs a human review before it ships
voice-confirm-power-off = Выключить компьютер? Нажмите для подтверждения

# Said under the ring before restarting, which waits for a click to confirm.
# SAFETY: needs a human review before it ships
voice-confirm-reboot = Перезагрузить? Нажмите для подтверждения

# Said under the ring before logging out, which waits for a click to confirm.
# SAFETY: needs a human review before it ships
voice-confirm-logout = Выйти из системы? Нажмите для подтверждения

# Said under the ring when the request is to find an app in Apps; the words the person said for it come in.
voice-looking-for-app = Ищу «{ $what }» в Приложениях

# Said under the ring when the request opens Apps (the store).
voice-apps = Приложения

# Said under the ring when the request opens the disks page of Settings; Drives is the page's name.
voice-drives = Накопители

# Said under the ring when the request opens Settings.
voice-settings = Настройки

# Said under the ring when the request closes the window in front.
voice-closing-window = Закрываю окно

# Said under the ring when an open app is closed; the app's name comes in.
voice-closing-app = Закрываю { $name }

# Said under the ring when no app has the name the person said; the name they said comes in.
voice-no-app = Нет приложения с названием { $name }

# Said under the ring when a window is brought to the front; the app's name comes in.
voice-showing-app = Показываю { $name }

# Said under the ring when an app is opened; the app's name comes in.
voice-opening-app = Открываю { $name }

# Said under the ring when the request was heard but not understood; what was heard comes in.
voice-heard-unknown = Trindle не распознал команду «{ $heard }»

# Said in the ring when voice has not been added yet.
voice-optional = Голосовое управление необязательно. Добавьте его в Настройках, на странице «Кольцо».
# Said in the ring when voice has not been added yet.
# Shown instead of voice-optional when the desktop has the bar.
voice-optional-bar = Голосовое управление необязательно. Добавьте его в Настройках, на странице «Панель».

# Said in the ring when voice has been added but is switched off.
voice-switched-off = Голосовое управление выключено. Включите его в Настройках, на странице «Кольцо».
# Said in the ring when voice has been added but is switched off.
# Shown instead of voice-switched-off when the desktop has the bar.
voice-switched-off-bar = Голосовое управление выключено. Включите его в Настройках, на странице «Панель».

# Said in the ring when the microphone cannot be opened; the reason comes after it.
voice-mic-failed = Trindle не смог получить доступ к микрофону: { $why }

# Said in the ring when the microphone's recorder would not start.
voice-mic-not-started = Trindle не смог получить доступ к микрофону, потому что программа записи не запустилась

# Said in the ring when listening stopped and nothing was recorded.
voice-nothing-recorded = Ничего не записано

# Said in the ring when the recording had no speech in it.
voice-nothing-heard-after = Trindle ничего не расслышал. Нажмите на середину кольца и говорите.
# Said in the ring when the recording had no speech in it.
# Shown instead of voice-nothing-heard-after when the desktop has the bar.
voice-nothing-heard-after-bar = Trindle ничего не расслышал. Нажмите и удерживайте кнопку меню и говорите.

# Said in the ring when the speech engine failed and gave no reason.
voice-whisper-failed = Whisper дал сбой

# Progress line while the build tools are added for the build; the names of the packages come in.
voice-installing-tools = Временно устанавливаю инструменты сборки: { $names }

# Progress line while whisper.cpp is built; its version comes in.
voice-building = Сборка whisper.cpp { $version } для голосового управления. Займёт минуту или две.

# Progress line while the speech model is downloaded (148 MB).
voice-fetching-model = Загружаю модель речи (148 МБ)

# Progress line while the build tools are taken away again.
voice-removing-tools = Теперь удаляю инструменты сборки

# Said once voice is added and ready to use.
voice-ready = Голосовое управление готово. Откройте кольцо, нажмите на середину и говорите.
# Said once voice is added and ready to use.
# Shown instead of voice-ready when the desktop has the bar.
voice-ready-bar = Голосовое управление готово. Нажмите и удерживайте кнопку меню и говорите.

# Said once voice is removed.
voice-removed = Голосовое управление удалено

# Shown in the terminal window that stays open, asking for Enter to close it.
voice-press-enter = Нажмите Enter, чтобы закрыть.

# Shown when the command is run with neither install nor remove.
voice-usage = использование: trindle-voice-setup install | remove

# Said when a step of the voice set-up fails. { $program } is the program that was run, with its first word.
voice-step-failed = { $program } завершился с ошибкой.

# Said when the whisper.cpp download isn't the one Trindle checks for, so nothing is built from it.
voice-whisper-fingerprint = Загруженный whisper.cpp не тот, который ожидал Trindle, поэтому он не собран.

# Said when the speech model download isn't the one Trindle checks for, so it isn't installed.
voice-model-fingerprint = Загруженная модель речи не та, которую ожидал Trindle, поэтому она не установлена.

# The reason after "Trindle couldn't access the microphone:" when the session has no private folder to keep a recording in.
voice-no-private-folder = нет доступной личной папки.
