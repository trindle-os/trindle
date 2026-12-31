# machine translated (Russian), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = Разрешения для { $app }

# Under the list of switches in the permission window when all start off.
store-ask-above-off = Пока ничего не разрешено

# SAFETY: needs a human review before it ships
# Tip of the button that turns every switch on.
store-ask-allow-all = Разрешить всё

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = Сохранить выбор
store-first-title = Разрешено для { $app }
store-first-asks = Сначала спрашивает
store-first-may-record = Может использоваться
store-first-next = Со следующего открытия
store-first-close = Закрыть
store-mic-asks = Разрешить { $app } использовать микрофон?
store-mic-late = { $app } больше не ждёт ответа. После разрешения нужно повторить попытку в { $app }.
store-mic-never = Никогда не разрешать
store-mic-allow = Разрешить
store-mic-always = Всегда разрешать
store-sandbox-did-not-open = { $app } не открылось в своей песочнице
store-sandbox-off-can = С выключенной песочницей { $app } может читать, изменять и удалять всё в этой учётной записи, а также менять то, что разрешено другим приложениям.
store-sandbox-on-may-not = С включённой песочницей { $app } может не открыться.
store-sandbox-turn-off = Выключить песочницу?
store-sandbox-flathub-can = Получив всё, что может разрешить Flatpak, { $app } может читать, изменять и удалять всё в этой учётной записи, а также менять то, что разрешено другим приложениям. Это не то же самое, что работа без песочницы, и этого может оказаться недостаточно.
store-sandbox-flathub-may-not = Без этого { $app } может не открыться.
store-sandbox-flathub-allow = Разрешить всё, что может разрешить Flatpak?
store-sandbox-from-flathub = { $app }, из Flathub
store-sandbox-no = Нет
store-sandbox-yes = Да
store-sandbox-not-saved = Не сохранено
store-sandbox-from-debian = { $package } { $version }, из Debian
store-sandbox-from-github = { $package } { $version }, из github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }, из файла
store-sandbox-from-image = { $file }, из файла
store-sandbox-where = Песочницу этого приложения можно выключить в разделе «Настройки», «Разрешения».
store-sandbox-flathub-where = Дополнительные разрешения можно выдать в разделе «Настройки», «Разрешения».
store-boxed-not-there = { $app } отсутствует на этом компьютере
store-boxed-not-there-package = Приложение удалено, а его ярлык остался.
store-boxed-not-there-file = Файл приложения исчез: { $file }
store-boxed-did-not-open = { $app } не открылось
store-boxed-part-missing = Не хватает нужного компонента.
store-boxed-older-off = Возможно, { $app } нужны старые окна
store-boxed-older-off-where = Для этого приложения они выключены в разделе «Настройки», «Разрешения».
store-boxed-files-refused = { $n ->
        [one] { $app } не получило { $n } файл
        [few] { $app } не получило { $n } файла
        [many] { $app } не получило { $n } файлов
       *[other] { $app } не получило { $n } файла
    }
store-boxed-files-refused-why = Ссылки и системные файлы ему никогда не передаются.
store-boxed-no-bus = { $app } открылось без некоторых компонентов
store-boxed-no-bus-why = Окно выбора файлов, значок в трее и уведомления не будут работать.
store-boxed-launchers-left = Не добавлены в приложения, так как другая программа имеет такое же имя или запуск в изолированной среде невозможен: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app }: не удалось открыть ссылку
store-link-no-browser = Браузер не выбран. Его можно выбрать в разделе «Настройки», «Приложения по умолчанию».
store-link-no-mail = Почтовое приложение не выбрано. Его можно выбрать в разделе «Настройки», «Приложения по умолчанию».
store-link-no-app = Нет приложения, которое открывает ссылки { $kind }.
store-link-not-started = Не удалось запустить { $opener }.
store-link-kind = Ссылки такого вида не открываются из песочницы.
store-link-many = Слишком много ссылок сразу.
store-link-asks = { $app } хочет открыть { $opener }
store-link-open = Открыть
