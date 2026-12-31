# machine translated (Russian), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Снимки

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = снимки снимок восстановить отменить откат вернуть резервная копия обновление сломалось btrfs snapper меню загрузки grub прежние версии старая версия предыдущая удалённый файл вернуть восстановление домашняя копии папка ежедневный скрытые файлы с точкой

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = Trindle не сделал снимок, потому что диск почти заполнен.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = сегодня в { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = вчера в { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = Не удалось перезапустить компьютер. Перезапустите его через кольцо.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = Не удалось перезапустить компьютер. Перезапустите его через панель.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = Создаётся снимок

# Said beside the set aside line while the space is freed.
settings-snap-freeing = Освобождается…

# Said beside the set aside line once the space is freed.
settings-snap-freed = Освобождено

# Said beside a snapshot while it is restored.
settings-snap-restoring = Восстанавливается

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = После следующего перезапуска система вернётся к снимку { $n }. Изменения с тех пор будут отложены, а не потеряны.

# SAFETY: needs a human review before it ships
# Said beside a snapshot while it is deleted.
settings-snap-deleting = Удаляется

# SAFETY: needs a human review before it ships
# Said beside a snapshot once it is deleted.
settings-snap-deleted = Удалено

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = Ожидание пароля…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = Снимок делается каждый день

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = Снимки больше не делаются

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Сохранено

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = Удаляются

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = Удалено

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] Снимков пока нет
        [one] { $n } снимок
        [few] { $n } снимка
        [many] { $n } снимков
       *[other] { $n } снимка
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = Первая будет сделана в течение суток.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = Они занимают { $size }, измерено { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Удалить все

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Снимки домашней папки

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Раз в день делает снимок всей домашней папки каждого пользователя компьютера, включая скрытые папки, такие как .config. Каждый снимок хранится выбранное число дней, затем удаляется. Folders может вернуть старую версию любого файла или файл, удалённый по ошибке: щёлкните по нему правой кнопкой и выберите «Предыдущие версии». Каждый человек видит только то, что мог видеть в тот день, поэтому закрытые домашние папки остаются закрытыми. Файл, открытый для других, остаётся для них открытым в этом снимке, пока снимок не удалят. Домашняя папка на отдельном диске не включается. Эти снимки хранятся отдельно от системных. Они занимают место на диске: удалённый или изменённый файл занимает место, пока не удалён последний снимок с ним. Их удаление сразу освобождает место для всех, и её нельзя отменить. Пока диск почти заполнен, снимки не делаются. Чтобы что-либо изменить здесь, нужен пароль администратора.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Ежедневный снимок домашней папки

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Все домашние папки целиком, включая скрытые, раз в день. Хранятся { $time }.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Хранить снимки

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Срок хранения

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Проверка снимков…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = Не удалось прочитать снимки.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = Система запущена из снимка { $n }, поэтому ничего из сделанного сейчас не сохранится.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n } снимок, создан { $when }.
        [few] { $n } снимка. Самый новый создан { $when }.
        [many] { $n } снимков. Самый новый создан { $when }.
       *[other] { $n } снимка. Самый новый создан { $when }.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = Снимков пока нет. Один делается перед каждым изменением программ.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, хранится до удаления

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Восстановить снимок

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Удалить снимок

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = Перезапустить сейчас

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = Они пока не настроены.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Снимки не настроены. Переустановка пакета trindle настроит их: sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = другой тип

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Снимкам нужна Btrfs. Система использует { $fs }.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Снимкам нужна Btrfs. Система использует { $fs }. Выберите Btrfs для системы при установке Debian.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = Снимков нет

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = Нет снимков

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = Снимков нет

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Загрузка…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = Не удалось прочитать снимки

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = Пока нет

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Сделать снимок сейчас

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Сначала перезапустите систему как обычно.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] { $n } старая система отложена после восстановления
        [few] { $n } старые системы отложены после восстановлений
        [many] { $n } старых систем отложено после восстановлений
       *[other] { $n } старой системы отложено после восстановлений
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Удалить

# Heading of the card for taking a snapshot.
settings-snap-take-one = Новый снимок

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = Запуск из снимка { $n }

# Under the Started from snapshot heading.
settings-snap-nothing-kept = Изменения не сохранятся.

# Heading of a line on the Before restoring card.
settings-snap-files-too = Личные файлы в снимках

# Heading of the card about what to know before restoring.
settings-snap-before = Перед восстановлением

# Help text of the Before restoring card (the information button).
settings-snap-before-about = Система запущена из снимка, поэтому ничего из сделанного сейчас не сохраняется. Чтобы оставить систему такой, нажмите «Восстановить снимок» рядом с ним в списке, затем перезапустите. Домашняя папка может быть частью системы. Тогда восстановление вернёт и личные файлы к прежнему виду, поэтому сначала скопируйте всё новое в надёжное место.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = Системные файлы заблокированы

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Заблокированы

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Разблокированы
