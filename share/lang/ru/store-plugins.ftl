# machine translated (Russian), not yet reviewed by a person.

# Tip of the round button that opens a plugin's settings.
store-plugins-open-settings = Открыть настройки

# Red words under the plugin catalogue when starting again did not work; the reason follows.
store-plugins-not-done = Не удалось запустить снова: { $why }

# Line of the built-in Pocketkey row.

# Said on a plugin's row when its update asks for a new permission and so waits for the person.
store-plugins-waits-for-you = Обновлению нужно новое разрешение, поэтому оно ждёт подтверждения.

# On a plugin's row: the version it has and the one that is ready.
store-plugins-waiting = Готова версия { $new }. Установлена { $mine }.

# On a plugin's row: the same, and what the new one asks for that the old one did not; the list and the note that it waits follow.
store-plugins-waiting-more = Установлена версия { $mine }. Версии { $new } нужно больше разрешений: { $more }. { $waits }

# Said after who is putting updates in, on the Updates and Plugins pages.
store-plugins-come-back = Кнопки вернутся, когда всё закончится.

# Line under the title of the Plugins page while the lists are read.
store-plugins-looking = Поиск плагинов…

# Line under the title of the Plugins page when there are no plugins at all.
store-plugins-none = Плагинов пока нет ни установленных, ни доступных

# Line under the title of the Plugins page when none are installed and some are on offer.
store-plugins-none-ready =
    { $n ->
        [one] Плагинов пока не установлено. { $n } готов к установке.
        [few] Плагинов пока не установлено. { $n } готовы к установке.
        [many] Плагинов пока не установлено. Готовы к установке: { $n }.
       *[other] Плагинов пока не установлено. Готовы к установке: { $n }.
    }

# How many plugins are installed, as part of a line.
store-plugins-count-installed =
    { $n ->
        [one] установлен { $n } плагин
        [few] установлено { $n } плагина
        [many] установлено { $n } плагинов
       *[other] установлено { $n } плагина
    }

# How many plugins have an update waiting, as part of a line.
store-plugins-count-have-update =
    { $n ->
        [one] у { $n } есть обновление
        [few] у { $n } есть обновления
        [many] у { $n } есть обновления
       *[other] у { $n } есть обновления
    }

# How many plugins have an update held back, as part of a line.
store-plugins-count-held =
    { $n ->
        [one] { $n } обновление отложено
        [few] { $n } обновления отложены
        [many] { $n } обновлений отложено
       *[other] { $n } обновления отложено
    }

# Line under the title of the Plugins page: how many are installed, with some updates held back.
store-plugins-line-held = { $installed }. { $held }.

# Line under the title of the Plugins page: how many are installed.
store-plugins-line-installed = { $installed }.

# Line under the title of the Plugins page: all are up to date.
store-plugins-line-current = { $installed }, все обновлены.

# Line under the title of the Plugins page: some have updates waiting.
store-plugins-line-updates = { $installed }, и { $have }.

# The same, with some updates held back.
store-plugins-line-updates-held = { $installed }, и { $have }. { $held }.

# On a plugin's card when it asks for nothing.
store-plugins-asks-nothing = Ничего не запрашивает

# On a plugin's card: what it asks for.
store-plugins-asks = Запрашивает: { $list }

# Title of the Plugins page.
store-plugins-title = Плагины

# On a plugin's card: the new version is ready and held back is not said.
store-plugins-version-ready = Установлена версия { $mine }. Готова версия { $new }.

# On a plugin's card: its installed version.
store-plugins-version-installed = Установлена версия { $version }

# On a plugin's card: the version on offer.
store-plugins-version-offered = Версия { $version }

# On a plugin's card: the version held back, with the end of the sentence.
store-plugins-version-held = { $words }.

# Tip of the round button that installs a plugin.
# SAFETY: needs a human review before it ships
store-plugins-install = Установить { $name }

# Tip of the round button that releases a plugin whose updates are held back.
store-plugins-release = Разрешить обновления для { $name }

# Tip of the round button that updates a plugin to a version.
store-plugins-update-to = Обновить до { $version }

# Heading of the card that says where plugins come from.
store-plugins-where = Источники плагинов

# Red words under a plugin that went in but whose background part is not running; the reason follows.
store-plugins-not-running = Плагин установлен, но его фоновая часть не работает: { $why }

# Red words under a plugin that could not be removed; the reason follows.
# SAFETY: needs a human review before it ships
store-plugins-not-removed = Не удалось удалить: { $why }

# Heading of the card on the Plugins page that lists the optional extras.
store-extras-title = Дополнения по желанию

# Name of the optional extra that lets an AI assistant work Trindle.
store-extras-mcp-name = Связь с помощником

# The line under the assistant connection's name.
store-extras-mcp-about = Позволяет ИИ-помощнику на компьютере смотреть настройки и менять их после получения разрешения.

# Tip of the round button that installs an optional extra. { $name } is its name.
store-extras-install = Установить { $name }

# Tip of the round button that removes an optional extra. { $name } is its name.
store-extras-remove = Деинсталлировать { $name }
# Red words at the top of Apps when a plugin asked for by its id is not in the catalogue.
store-plugins-not-found = Плагин не найден
