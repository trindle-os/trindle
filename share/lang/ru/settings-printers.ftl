# machine translated (Russian), not yet reviewed by a person.

# Sentence at the top of the page when there are no printers.
settings-printers-sum-none = Принтеров пока нет. Найденные в сети принтеры перечислены ниже.

# Sentence at the top of the page when the printer used first is paused.
settings-printers-sum-paused = { $name } приостановлен, поэтому пока на нём ничего не печатается.

# Sentence at the top of the page when the printer used first is printing.
settings-printers-sum-printing = { $name } печатает.

# Sentence at the top of the page when the printer used first is ready.
settings-printers-sum-ready = Готово к печати на { $name }.

# Sentence at the top of the page for any other state of the printer used first; the state is a word CUPS gives.
settings-printers-sum-state = { $name }: { $state }.

# Sentence at the top of the page when one printer is set up and none is chosen to print on first.
settings-printers-sum-one-unchosen = { $name } настроен, но принтер по умолчанию не выбран.

# Sentence at the top of the page when several printers are set up and none is chosen to print on first.
settings-printers-sum-many-unchosen = Настроено принтеров: { $n }, но принтер по умолчанию не выбран.

# Red words under the Print jobs line when a job number is not one CUPS knows.
settings-printers-bad-job = Такого задания больше нет.

# SAFETY: needs a human review before it ships
# Shown beside a print job after it was cancelled.
settings-printers-cancelled = Отменено

# Red words when CUPS fails and says nothing more.
settings-printers-lpstat-failed = Не удалось проверить принтеры. Повторите попытку.

# Red words when Trindle cannot reach CUPS at all, after trying twice.
printers-unreachable = Служба печати не работает или недоступна.

# Words in the ring while the network is searched for printers.
settings-printers-searching = Поиск

# Words in the ring when the search is finished.
settings-printers-search-done = Готово

# Shown beside a printer after it was made the one used first.
settings-printers-default-now = Теперь по умолчанию

# Shown beside a printer after a test page was sent.
settings-printers-sent = Отправлено

# SAFETY: needs a human review before it ships
# Shown beside a printer after it was removed.
settings-printers-removed = Удалён

# Red words under the By its address line when nothing was typed.
settings-printers-type-address = Сначала введите адрес принтера.

# Shown under the By its address line while the printer is added.
settings-printers-adding = Добавляется…

# Shown beside a printer or the address line after it was added.
settings-printers-added = Добавлен

# Shown beside a found printer while a driver is looked for.
settings-printers-finding-driver = Поиск драйвера…

# Heading of a print job in the queue: its number and the printer.
settings-printers-job = Задание { $number } на { $printer }

# Small line under a print job: who sent it, how big it is and when.
settings-printers-job-sub = { $user }, { $size }, { $when }

# Tip of the cross button that cancels a print job.
settings-printers-cancel-job = Остановить печать

# Heading of the card that lists waiting print jobs.
settings-printers-jobs = Задания печати

# Line in the Print jobs card when CUPS does not answer.
settings-printers-cups-silent = CUPS не отвечает

# Small line under "CUPS is not answering" in the Print jobs card.
settings-printers-queue-unreadable = Не удалось прочитать очередь.

# Line in the Print jobs card while the queue is first read, and on the page while it is read.
settings-printers-looking = Просмотр…

# Line in the Print jobs card when no job is waiting.
settings-printers-nothing-waiting = Ничего не ждёт

# State of a printer shown in its small line when it is paused.
settings-printers-state-paused = Приостановлен

# State of a printer shown in its small line when it is idle.
settings-printers-state-idle = Простаивает

# State of a printer shown in its small line when it is printing.
settings-printers-state-printing = Печатает

# Small line under a printer that is the one used first: "Default" and its state.
settings-printers-default-state = По умолчанию, { $state }

# Tip of the star button that makes a printer the one used first.
settings-printers-make-default = Использовать по умолчанию

# Tip of the button that prints a test page.
settings-printers-test-page = Пробная страница

# Tip of the bin button that removes a printer.
settings-printers-remove = Убрать принтер

# Line in the Add a printer card when the search needs a program that is missing.
settings-printers-needs-filters = Для поиска нужен cups-filters

# Small line under it; the command is to be typed as it is.
settings-printers-install-filters = Чтобы установить его, выполните: sudo apt install cups-filters

# Tip of the plus button that adds a printer that was found.
settings-printers-add-found = Добавить принтер

# Line in the Add a printer card when the search found nothing new.
settings-printers-nothing-new = Новых не найдено

# Placeholder of the box where a printer's address is typed.
settings-printers-address-placeholder = 192.168.1.50

# Tip of the button that adds the printer whose address was typed.
settings-printers-add-it = Добавить принтер

# Heading of the line where a printer's address is typed.
settings-printers-by-address = Добавить по адресу

# Heading of the card for adding printers.
settings-printers-add-card = Добавить принтер

# Name of the page in the list of settings pages.
settings-printers-title = Принтеры

# Words the settings search looks for on this page (not shown).
settings-printers-keywords = принтер печать сканер

# Headline of the page when printing is not installed.
settings-printers-top-not-installed = Печать не установлена.

# Headline of the page when printing has not answered yet.
settings-printers-top-looking = Просмотр…

# Headline of the page when the printing service does not answer.
settings-printers-top-silent = Trindle не может связаться со службой печати, поэтому сейчас ничего нельзя напечатать.

# Heading of the card shown when printing is not installed.
settings-printers-printing = Печать

# Help text (i button) of that card.
settings-printers-printing-about = Для печати нужен CUPS, который не установлен. После установки Trindle сам находит принтеры в сети.

# Line in that card.
settings-printers-unavailable = Печать недоступна

# Small line under it; the command is to be typed as it is.
settings-printers-install-cups = Установите его командой: sudo apt install cups

# Line in that card.
settings-printers-then-found = Поиск принтеров

# Small line under "CUPS is not answering" in the Printers card.
settings-printers-service = Служба печати

# Line in the Printers card when there are none.
settings-printers-none = Принтеров пока нет

# Heading of the card that lists the printers.
settings-printers-card = Принтеры

# Red words under a page range box that cannot be used.
printers-bad-range = Укажите номера страниц, например 1-3, 5

# Red words under a copies box that cannot be used.
printers-bad-copies = Укажите от 1 до 99 копий

# Name of the choice to print on one side of the paper.
printers-sides-one = Одна сторона

# Name of the choice to print on both sides, turning the page on its long edge.
printers-sides-long = Обе, по длинному краю

# Name of the choice to print on both sides, turning the page on its short edge.
printers-sides-short = Обе, по короткому краю

# Name of the A4 paper size.
printers-paper-a4 = A4

# Name of the A3 paper size.
printers-paper-a3 = A3

# Name of the A5 paper size.
printers-paper-a5 = A5

# Name of the US Letter paper size.
printers-paper-letter = Letter

# Name of the US Legal paper size.
printers-paper-legal = Legal

# Name of the choice to print the page upright (portrait).
printers-orientation-portrait = Книжная

# Name of the choice to print the page sideways (landscape).
printers-orientation-landscape = Альбомная

# Red words when a printing error is a refusal because the account is not in the lpadmin group.
printers-not-allowed = Нет разрешения. Учётная запись должна входить в группу lpadmin. Добавьте её, затем выйдите и войдите снова.

# Red words when CUPS refuses and gives no reason.
printers-refused = CUPS не принял запрос.

# Red words when the printer name chosen is not one CUPS accepts.
printers-bad-name = Такое имя принтера не допускается. Выберите другое.

# Red words when printing is not installed on the computer.
printers-not-installed = Печать не установлена.

# Red words when the printer chosen has been removed since.
printers-gone = { $name } больше не настроен.

# Red words when the printer chosen is paused.
printers-paused = { $name } приостановлен.

# Red words when sending the document to CUPS took too long.
printers-too-slow = Документ отправлялся слишком долго. Повторите попытку.

# Red words when a print job could not be cancelled.
settings-printers-not-cancelled = Не удалось отменить задание. Повторите попытку.

# Red words when a printer could not be made the default.
settings-printers-not-default = Не удалось назначить принтер по умолчанию. Повторите попытку.

# Red words when the test page could not be sent.
settings-printers-not-sent = Не удалось отправить пробную страницу. Проверьте, что принтер включён, и повторите попытку.

# Red words when a printer could not be removed.
settings-printers-not-removed = Не удалось удалить принтер. Повторите попытку.

# Red words when a printer could not be added.
settings-printers-not-added = Не удалось добавить принтер. Проверьте, что он включён, и повторите попытку.

# Red words when the list of printers could not be read.
settings-printers-not-read = Не удалось прочитать список принтеров. Повторите попытку.
# Name of a print job with no title, listed on the Printers page.
printers-job-untitled = Документ без названия
# Name given to a print queue when none can be made from the printer's address. Plain letters and digits only.
printers-queue-unnamed = Printer
# Red words when a document could not be printed. { $why } is what CUPS said.
printers-failed-with-reason = Не удалось напечатать. { $why }
