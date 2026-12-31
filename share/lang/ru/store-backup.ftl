# machine translated (Russian), not yet reviewed by a person.

# A refusal of a restore; the reason, written as the end of a sentence, follows "because".
# SAFETY: needs a human review before it ships
store-refusal-nothing = Ничего не восстановлено, потому что { $why }.

# A refusal of a restore that went part of the way; the reason follows "because".
# SAFETY: needs a human review before it ships
store-refusal-part = Trindle восстановил только часть резервной копии, потому что { $why }.

# The reason when the backup holds a link or something else that would reach outside the folder it goes into.
# SAFETY: needs a human review before it ships
store-because-outside = в резервной копии есть ссылка или что-то ещё, что выходило бы за пределы папки, куда её распаковывают

# The reason when something on this computer stands where part of the backup needs to go.
store-because-in-the-way = на компьютере уже что-то есть там, куда должна попасть часть резервной копии

# The reason when there is nowhere to unpack the backup.
store-because-no-unpack = негде распаковать резервную копию

# The reason when the file is not a Trindle backup.
store-because-not-trindle = этот файл не является резервной копией Trindle

# The reason when the backup's list is damaged or too big.
store-because-damaged-list = резервная копия повреждена, и её список не удалось прочитать

# The reason when the file is not a Flat backup.
store-because-not-flat = этот файл не похож на резервную копию Flat

# The reason when the file holds no Flat list of apps.
store-because-no-flat-list = в этом файле нет списка приложений Flat

# The reason when the backup was made by a newer Flat than Trindle can read.
store-because-newer-flat = она создана более новой версией Flat, чем может прочитать Trindle

# The reason when the file holds no apps.
store-because-no-apps = в этом файле нет приложений

# The reason when the backup could not be read; the system's own reason follows.
store-because-not-read = не удалось прочитать резервную копию: { $why }

# The reason when the program gave none.
store-because-none = причина не указана

# The reason when the system said permission was denied.
# SAFETY: needs a human review before it ships
store-because-permission = Trindle не разрешено записывать туда

# The reason when the disk is full.
store-because-space = на компьютере не осталось места

# The reason when a part of the computer is read-only.
store-because-read-only = эта часть компьютера доступна только для чтения

# The reason when the person's disk quota is used up.
store-because-quota = место, выделенное для учётной записи, закончилось

# The reason when a file or program is missing.
store-because-missing = не хватает нужного ему файла или программы

# The reason when no reason could be read from the program's last line.
store-because-failed = сбой

# The reason when the backup has no name to be written under.
store-because-no-name = у неё нет имени

# The reason when a backup's settings for an app reach outside the app's own folder.
# SAFETY: needs a human review before it ships
store-because-outside-own = её настройки в резервной копии выходят за пределы её собственной папки

# The reason when something is too big to be read whole.
store-because-too-big = она слишком велика, чтобы её прочитать

# The reason when an app's settings in the backup do not match their checksum.
# SAFETY: needs a human review before it ships
store-because-checksum = её настройки в резервной копии повреждены или изменены

# Said when the person's account picture was not put back; the reason follows.
store-refusal-picture-only = Всё восстановлено, кроме картинки учётной записи. { $why }

# Said when something else failed and the account picture was not put back either.
store-refusal-picture-too = { $words } Картинка учётной записи тоже не восстановлена. { $why }

# Said when the pkexec program could not be started.
store-refusal-pkexec = Не удалось запросить пароль: { $why }

# Said when the backup could not be read at all.
store-refusal-not-read-from = Не удалось прочитать из резервной копии: { $why }.

# Said when a backup was not made; the reason follows "because".
store-backup-not-made = Резервная копия не создана, потому что { $why }.

# Beside the size of a part of the backup that is not there yet.
store-backup-nothing-yet = пока ничего

# Beside the size of a part of the backup: about how big it is.
store-backup-about = около { $size }

# Step shown while Trindle's own settings and AppImages are put back.
store-backup-step-trindle = Восстановление настроек Trindle и AppImage…

# Said after a restore when some apps could not be installed because Flatpak refused them.
store-not-installed-failed = Настройки и данные восстановлены, но Flatpak не смог установить приложения: { $failed }.

# Said after a restore when some apps were left out before Flatpak was asked.
store-not-installed-refused = Настройки и данные восстановлены, но приложения не установлены: { $refused }.

# Said among what could not be done, when some apps were skipped because their names were not valid.
store-flat-skipped =
    { $n ->
        [one] Trindle пропустил { $n } приложение, так как его имя недопустимо.
        [few] Trindle пропустил { $n } приложения, так как их имена недопустимы.
        [many] Trindle пропустил { $n } приложений, так как их имена недопустимы.
       *[other] Trindle пропустил { $n } приложения, так как их имена недопустимы.
    }

# Said beside an app whose source is not secure: the source's name is given.
# SAFETY: needs a human review before it ships
store-flat-not-secure = источник { $name } не зашифрован, поэтому Trindle его не использовал

# Said when a source is not on this computer and the backup does not say where it is.
store-flat-no-address = источника { $name } нет на компьютере, а в резервной копии не указано, где он

# Said among what could not be done: an app's settings failed their checks.
store-flat-settings-checks = настройки { $name } (потому что их копия в резервной копии не прошла проверки)

# Said among what could not be done: the name of an app's source is not valid.
store-flat-source-name = { $name } (так как имя его источника недопустимо)

# Said among what could not be done: something and the reason it was not put back.
store-flat-failed-because = { $what } (потому что { $why })

# Said among what could not be done: the app Flatpak refused.
store-flat-flatpak-refused = { $name } (Flatpak не смог установить: { $why })

# Said among what could not be done when there was nowhere to unpack the backup.
store-flat-nowhere = всё (потому что негде распаковать резервную копию)

# Said among what could not be done when the backup holds Flatpak apps and Flatpak is not installed on this computer.
store-flat-no-flatpak = все приложения Flatpak (так как Flatpak не установлен)

# Said among what could not be done: the settings that apply to every app.
store-flat-every-app = разрешения для каждого приложения

# Said among what could not be done: one app's settings.
store-flat-app-settings = настройки { $name }

# Said when an app's settings could not be put back and the old folder was kept.
# SAFETY: needs a human review before it ships
store-flat-kept-as = { $why }. То, что было там раньше, сохранено как { $path }: { $error }

# Step shown for each app being installed, with its place in the list.
store-flat-step-installing = Установка { $name } ({ $at } из { $total })…

# Step shown for each app's settings being put back, with its place in the list.
store-flat-step-settings = Восстановление настроек { $name } ({ $at } из { $total })…

# Summary of a restore from a Flat backup: how many apps were installed.
store-flat-summary-installed =
    { $n ->
        [one] Установлено приложений: { $n }.
        [few] Установлено приложений: { $n }.
        [many] Установлено приложений: { $n }.
       *[other] Установлено приложений: { $n }.
    }

# Summary of a restore: how many apps had their settings put back.
store-flat-summary-settings =
    { $n ->
        [one] Возвращены настройки одного приложения.
        [few] Возвращены настройки { $n } приложений.
        [many] Возвращены настройки { $n } приложений.
       *[other] Возвращены настройки { $n } приложений.
    }

# Summary of a restore: how many apps were already installed and left alone.
store-flat-summary-already =
    { $n ->
        [one] { $n } приложение уже было установлено.
        [few] { $n } приложения уже были установлены.
        [many] { $n } приложений уже были установлены.
       *[other] { $n } приложения уже были установлены.
    }

# Summary of a restore: what could not be put back, as a list.
store-flat-summary-failed = Пропущено: { $list }.
# Said among what could not be done when a backup's permissions asked for more than the app had: only ones that take access away are put back.
store-flat-grants-left-out = { $what }: Trindle восстановил только разрешения, которые отбирают доступ.
