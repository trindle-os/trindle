## What an app can be allowed to do. Each permission has a name (said after
## "asks for", as in "Weather asks for the internet and sound"), a title, and
## for some a warning.

access-network-name = интернет
access-sound-name = звук
access-microphone-name = микрофон
access-camera-name = камера
access-sound-and-microphone-name = звук и микрофон
access-files-name = папки «Документы», «Загрузки», «Изображения», «Музыка», «Видео» и «Рабочий стол»

access-home-name = всё в домашней папке, включая скрытые файлы настроек
access-devices-name = камеру и другие подключённые устройства
access-bluetooth-name = устройства Bluetooth, например наушники
access-notifications-name = уведомления
access-background-name = запуск при входе в систему
access-screen-name = снимки экрана, скопированное и набор текста как с клавиатуры
access-x11-name = показ своих окон по-старому, из-за чего он может следить за другими старыми программами и за тем, что в них вводят
access-computer-name = работу вне своей изолированной среды, со всем, что доступно учётной записи
access-control-name = управление клавиатурой, мышью и буфером обмена
access-capture-name = передачу мыши и клавиатуры другому компьютеру
access-copied-name = скопированные файлы
access-summon-name = открытие кольца поверх полноэкранного окна, как будто нажата клавиша
# Shown instead of access-summon-name when the desktop has the bar.
access-summon-name-bar = открытие меню панели поверх полноэкранного окна, как будто нажата клавиша
access-listen-name = доступ к нему с других компьютеров локальной сети
access-home-network-name = только устройства локальной сети
access-usb-devices-name = сканеры и устройства USB
access-expand-name = раскрытие коротких кодов по мере набора
access-accessibility-name = чтение вслух каждого окна
access-float-name = удержание кнопки на экране поверх окон
access-type-name = ввод его слов в используемое окно и их копирование после нажатия его кнопки или сочетания клавиш
access-selection-name = однократное чтение выделенного текста сразу после нажатия его сочетания клавиш или кнопки
access-unnamed-name = что-то без названия
access-flathub-everything-name = всё, что может разрешить Flatpak
access-flathub-everything-warning = Получив всё, что может разрешить Flatpak, он может читать, изменять и удалять всё в этой учётной записи, а также менять то, что разрешено другим приложениям. Это не то же самое, что работа без песочницы.
access-sandbox-off-name = открытие с выключенной песочницей
access-sandbox-off-warning = С выключенной песочницей он может читать, изменять и удалять всё в этой учётной записи, а также менять то, что разрешено другим приложениям. Его настройки в этом случае хранятся в домашней папке, а не в его песочнице.

access-control-warning = Вводит текст, щёлкает и читает скопированное, как человек за клавиатурой. Разрешайте только доверенному плагину.
# Said under control in the permission window for a plugin with a part that runs from login.
# SAFETY: needs a human review before it ships
access-control-background = Его фоновая часть может в любой момент двигать мышь и печатать.
access-capture-warning = Пока указатель на другом компьютере, всё набранное и нажатое уходит плагину. Разрешайте только доверенному плагину.
access-copied-warning = Читает только файлы, скопированные, пока доступ разрешён, и ничего больше. Разрешайте только доверенному плагину.
access-summon-warning = Открывает кольцо, которое забирает весь ввод, поверх игры или фильма без нажатия клавиш. Разрешайте только доверенному плагину.
# Shown instead of access-summon-warning when the desktop has the bar.
access-summon-warning-bar = Открывает меню панели, которое забирает весь ввод, поверх игры или фильма без нажатия клавиш. Разрешайте только доверенному плагину.
access-home-network-warning = Обращается к любому устройству локальной сети, включая роутер, но не к интернету. Разрешайте только доверенному плагину.
access-usb-devices-warning = Использует сканеры и устройства для изображений, подключённые при запуске, и никакие другие устройства USB. Разрешайте только доверенному плагину.
access-expand-warning = Trindle следит за вводом, ищет коды плагина и вставляет вместо них его слова. Плагин никогда не видит, что вводится. Разрешайте только доверенному плагину.
access-accessibility-warning = Читает всё на экране. Как и любая программа чтения с экрана, также нажимает кнопки и вводит текст в других окнах, хотя собственной клавиатуры и мыши не имеет. Разрешайте только доверенному плагину.
# SAFETY: needs a human review before it ships
access-type-warning = Десять минут после нажатия кнопки или сочетания клавиш вводит текст в используемое окно и заменяет скопированное. Введённое и скопированное не видит. Разрешайте только доверенному плагину.
# SAFETY: needs a human review before it ships
access-selection-warning = При каждом нажатии кнопки или сочетания клавиш один раз, в течение пяти секунд, читает выделенный в любом окне текст, который может быть личным. Изменить его не может. Разрешайте только доверенному плагину.

## Titles (for a tooltip) and the line under a switch, which says what switching it off means.
access-network-title = Интернет
access-sound-title = Воспроизводить звук
access-microphone-title = Микрофон
access-camera-title = Камера
access-sound-and-microphone-title = Воспроизводить звук и пользоваться микрофоном
access-files-title = Папки «Документы», «Загрузки», «Изображения», «Музыка», «Видео» и «Рабочий стол»
access-home-title = Всё в домашней папке, включая скрытые файлы настроек
access-devices-title = Камера и другие устройства
access-bluetooth-title = Устройства Bluetooth
access-notifications-title = Показывать уведомления
access-background-title = Запускаться при входе в систему
access-screen-title = Снимать экран, читать скопированное и вводить текст как с клавиатуры
access-x11-title = Показывать свои окна по-старому, из-за чего он может следить за другими старыми программами и за тем, что в них вводят
access-computer-title = Работать вне своей изолированной среды, со всем, что доступно учётной записи
access-sandbox-off-title = Открываться с выключенной песочницей
access-flathub-everything-title = Всё, что может разрешить Flatpak
access-control-title = Управлять клавиатурой, мышью и буфером обмена
access-capture-title = Передавать мышь и клавиатуру
access-copied-title = Читать скопированные файлы
access-summon-title = Открывать кольцо поверх полноэкранного окна, как будто нажата клавиша
# Shown instead of access-summon-title when the desktop has the bar.
access-summon-title-bar = Открывать меню панели поверх полноэкранного окна, как будто нажата клавиша
access-listen-title = Доступен в локальной сети
access-home-network-title = Обращаться к локальной сети
access-usb-devices-title = Пользоваться сканерами и устройствами USB
access-expand-title = Раскрывать короткие коды
access-accessibility-title = Читать окна вслух
# SAFETY: needs a human review before it ships
access-float-title = Держать кнопку на экране
# SAFETY: needs a human review before it ships
access-type-title = Вводить слова в используемое окно и копировать их
# SAFETY: needs a human review before it ships
access-selection-title = Читать выделенный текст
access-unnamed-title = Доступ без названия

## The few words on a plugin's row of the Permissions page.
access-note-acts-as-you = действует как человек за клавиатурой
access-note-home-network = обращается к любому устройству локальной сети
access-note-usb-devices = использует сканеры и устройства для работы с изображениями
access-note-expand = вводит текст в окна
access-note-sandbox-off = Песочница выключена
access-note-flathub-everything = Всё, что может разрешить Flatpak
access-note-selection = читает выделенный текст
access-note-accessibility = читает всё на экране

access-listen-detail = { $ports }, только с компьютеров локальной сети. Нужен также доступ к интернету.

## A request that is unusual for the kind of app that makes it.
access-unusual = Необычно для { $kind }. Разрешайте, только если источнику программы можно доверять.
access-kind-terminal = терминала
access-kind-calculator = калькулятора
access-kind-photo = программы для фото
access-kind-text-editor = текстового редактора
access-kind-browser = браузера
access-kind-office = офисной программы
access-kind-graphics = графической программы
access-kind-game = игры
access-kind-sound-video = программы для звука и видео
access-kind-programming = инструмента для программистов
access-kind-utility = служебной программы
access-kind-other = такой программы
