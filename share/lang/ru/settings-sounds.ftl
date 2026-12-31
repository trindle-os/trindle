# machine translated (Russian), not yet reviewed by a person.

# Name of the Settings page about event sounds, in the list and as its heading.
settings-sounds-title = Звуки

# Words a person might type into the Settings search to find the sounds page; separate them with spaces.
settings-sounds-keywords = звук звуки сигнал запуск вход выход завершение работы выключение зарядка зарядное подключено отключено батарея предупреждение писк тихо свои добавить файл wav ogg mp3

# First choice in each moment's list of sounds: that moment makes no sound.
settings-sounds-off = Выкл.

# Sentence at the top of the page when no moment makes a sound.
settings-sounds-top-none = Всё беззвучно.

# Sentence at the top of the page when every moment makes a sound.
settings-sounds-top-all = Все звуки включены.

# Sentence at the top of the page when some moments make a sound; { $n } is how many of the { $total } do.
settings-sounds-top-some =
    { $n ->
        [one] Звуки включены: { $n } из { $total }. Остальные выключены.
        [few] Звуки включены: { $n } из { $total }. Остальные выключены.
        [many] Звуки включены: { $n } из { $total }. Остальные выключены.
       *[other] Звуки включены: { $n } из { $total }. Остальные выключены.
    }

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-open = Открытие Trindle

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-close = Закрытие Trindle

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-sunrise = Восход

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-sunset = Закат

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-rising = Подъём

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-falling = Спад

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-alert = Сигнал

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-bell = Колокольчик

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-glass = Стекло

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-pop = Хлопок

# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-login = Вход в систему

# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-logout = Выход, перезагрузка и выключение

# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-plug = Зарядное устройство подключено

# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-unplug = Зарядное устройство отключено

# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-battery = Низкий заряд батареи

# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-notification = Появляется уведомление

# Heading of the logging out line.
settings-sounds-moment-logout-short = Выход из системы

# Heading of the notifications line.
settings-sounds-moment-notification-short = Уведомления

# Heading and slider name for the volume of the logging in and out sounds.
settings-sounds-volume-coming = Громкость входа и выхода

# Heading and slider name for the volume of notification sounds.
settings-sounds-volume-notifications = Громкость уведомлений

# Heading and slider name for the volume of the charger and battery sounds.
settings-sounds-volume-power = Громкость звуков питания

# Name of the round button that plays the sound chosen for a moment, or an added sound.
settings-sounds-hear = Воспроизвести

# Name of the button that opens a window to add sound files.
settings-sounds-add = Добавить звуковые файлы

# Name of the button that opens the folder where added sounds are kept.
settings-sounds-open-folder = Открыть папку звуков

# Red words under the add sounds line when the folder could not be opened.
settings-sounds-folder-not-opened = Не удалось открыть папку.

# Red words under the add sounds line when the folder for added sounds could not be made.
settings-sounds-folder-not-made = Не удалось создать папку для добавленных звуков.

# Name of the button that plays the sound being added, when one of the same name is already there.
settings-sounds-hear-new = Воспроизвести новый звук

# Name of the button that plays the sound already there, when one of the same name is being added.
settings-sounds-hear-old = Воспроизвести имеющийся звук

# Heading of the line for adding sounds.
settings-sounds-add-heading = Добавить звуки

# Name of the bin button that removes a sound added by the person.
settings-sounds-remove = Убрать звук

# Heading of the line shown when no sounds have been added.
settings-sounds-none-yet = Ничего не добавлено

# Red words under a moment's line when its chosen sound file is gone.
settings-sounds-gone = Этого звука больше нет на компьютере. Выберите другой.

# Red words under a line when a sound would not play.
settings-sounds-would-not-play = Звук не воспроизвёлся. Проверьте колонки в разделе «Звук».

# Title of the window for choosing sound files.
settings-sounds-chooser-title = Выберите звуковые файлы

# Name of the filter in the window for choosing sound files that shows only sounds.
settings-sounds-chooser-filter = Звуки

# Red words under the add sounds line when a chosen file is not a sound; { $name } is the file name.
settings-sounds-not-playable = Trindle не может проиграть { $name }, потому что не распознаёт этот тип файла.

# Red words under the add sounds line when a file could not be copied in; { $name } is the file name.
settings-sounds-not-copied = Не удалось скопировать { $name }.

# Words under the add sounds line after sounds were added; { $n } is how many.
settings-sounds-added =
    { $n ->
        [one] Добавлен { $n } звук
        [few] Добавлено { $n } звука
        [many] Добавлено { $n } звуков
       *[other] Добавлено { $n } звука
    }

# Red words under the question about a sound of the same name when it could not be replaced; { $name } is the file name.
settings-sounds-not-replaced = Не удалось заменить { $name }.

# Words after one sound took the place of the one there; { $name } is the file name.
settings-sounds-replaced-one = Заменено: { $name }

# Words after several sounds took the place of the ones there; { $n } of { $total } were done.
settings-sounds-replaced-some = Заменено { $n } из { $total }

# Red words under a sound's line when it could not be removed.
settings-sounds-not-removed = Не удалось удалить.

# Red words under a moment's line when its sound was removed and the moment could not be set back to its own sound.
settings-sounds-not-set-back = Звук удалён, но не удалось вернуть событию обычный звук.

# Title of the card with the sounds for logging in and out and notifications.
settings-sounds-coming-title = Вход и выход

# Title of the card with the charger and battery sounds.
settings-sounds-power-title = Питание

# Title of the card with the sounds the person added.
settings-sounds-own-title = Свои звуки
