store-driver-head = { $name } содержит драйвер или фоновую службу, поэтому не может работать в песочнице.
store-driver-install = Установить
store-driver-ask = Установить { $name } для всего компьютера?
store-driver-warning-driver = Пакет содержит драйвер, поэтому не может работать в песочнице. Он становится частью системы и может читать, изменять и удалять всё на этом компьютере. Из-за неисправного драйвера компьютер может не загрузиться.
store-driver-warning-service = Пакет содержит фоновую службу, поэтому не может работать в песочнице. Он становится частью системы и может читать, изменять и удалять всё на этом компьютере.
store-driver-warning-both = Пакет содержит драйвер и фоновую службу, поэтому не может работать в песочнице. Он становится частью системы и может читать, изменять и удалять всё на этом компьютере. Из-за неисправного драйвера компьютер может не загрузиться.
store-driver-row-file = Файл
store-driver-row-holds = Содержит
store-driver-row-also = Также устанавливает
store-driver-row-removes = Удаляет
store-driver-row-snapshot = Снимок
store-driver-row-updates = Обновления
store-driver-updates-none = Нет
store-driver-updates-source = Из собственного источника
store-driver-also =
    { $count ->
        [0] Ничего
        [one] { $count } пакет из Debian
        [few] { $count } пакета из Debian
        [many] { $count } пакетов из Debian
       *[other] { $count } пакета из Debian
    }
store-driver-nothing = Ничего
store-driver-snapshot-made = Создаётся заранее
store-driver-snapshot-none = Недоступен
store-driver-holds-driver = Драйвер
store-driver-holds-service = Фоновая служба
store-driver-holds-startup = Сценарии запуска
store-driver-holds-kernel = Компонент ядра
store-driver-holds-source = Источник программ
store-driver-holds-key = Ключ подписи
store-driver-holds-setuid = Программа с правами администратора: { $file }
store-driver-holds-sudo = Правило sudo: { $file }
store-driver-holds-polkit = Правило разрешений: { $file }
store-driver-holds-cron = Задача по расписанию: { $file }
store-driver-holds-more = Ещё { $count }
store-driver-cancel = Отмена
store-driver-go = Установить
store-driver-reading = Чтение пакета…
store-driver-installing = Установка
store-driver-installed = { $name } установлен для всего компьютера.
store-driver-restart = Перезагрузите компьютер для завершения.
store-driver-secure-key = При включённом Secure Boot этот драйвер не загрузится, пока не будет одобрен ключ драйверов этого компьютера.
store-driver-secure-module = При включённом Secure Boot этот драйвер может не загрузиться.
store-driver-no-snapshot = Не удалось создать снимок. Установить без него?
store-driver-changed = Состав установки изменился. Проверьте его ещё раз.
store-driver-row-driver = Драйвер, для всего компьютера
store-driver-row-service = Служба, для всего компьютера
store-driver-row-both = Драйвер и служба, для всего компьютера
store-driver-row-half = Не завершено
store-driver-uninstall = Деинсталлировать
store-driver-stays = Останется: { $what }
store-driver-stays-headers = Заголовки Linux
store-driver-removed = Удалено: { $what }
store-driver-un-ask = Деинсталлировать { $name }?
store-driver-un-driver =
    { $count ->
        [0] Драйвер будет удалён. После этого компьютер нужно перезагрузить.
        [one] Будут удалены драйвер и { $count } пакет, установленный вместе с ним. После этого компьютер нужно перезагрузить.
        [few] Будут удалены драйвер и { $count } пакета, установленные вместе с ним. После этого компьютер нужно перезагрузить.
        [many] Будут удалены драйвер и { $count } пакетов, установленных вместе с ним. После этого компьютер нужно перезагрузить.
       *[other] Будут удалены драйвер и { $count } пакета, установленных вместе с ним. После этого компьютер нужно перезагрузить.
    }
store-driver-un-both =
    { $count ->
        [0] Будут удалены драйвер и его фоновая служба. После этого компьютер нужно перезагрузить.
        [one] Будут удалены драйвер, его фоновая служба и { $count } пакет, установленный вместе с ним. После этого компьютер нужно перезагрузить.
        [few] Будут удалены драйвер, его фоновая служба и { $count } пакета, установленные вместе с ним. После этого компьютер нужно перезагрузить.
        [many] Будут удалены драйвер, его фоновая служба и { $count } пакетов, установленных вместе с ним. После этого компьютер нужно перезагрузить.
       *[other] Будут удалены драйвер, его фоновая служба и { $count } пакета, установленных вместе с ним. После этого компьютер нужно перезагрузить.
    }
store-driver-un-service =
    { $count ->
        [0] Фоновая служба будет удалена.
        [one] Будут удалены фоновая служба и { $count } пакет, установленный вместе с ней.
        [few] Будут удалены фоновая служба и { $count } пакета, установленные вместе с ней.
        [many] Будут удалены фоновая служба и { $count } пакетов, установленных вместе с ней.
       *[other] Будут удалены фоновая служба и { $count } пакета, установленных вместе с ней.
    }
store-driver-not-offered = В файле нет ни драйвера, ни фоновой службы.
store-driver-unreadable = Не удалось прочитать пакет.
store-driver-bad-path = Пакет содержит путь к файлу, ведущий за пределы отведённого ему места.
store-driver-arch = Пакет предназначен для компьютеров { $arch }.
store-driver-trindle = Пакет является частью Trindle.
store-driver-essential = Пакет объявляет себя необходимым.
store-driver-debian-name = В Debian есть пакет с именем { $name }.
store-driver-no-lists = Список пакетов Debian отсутствует. Сначала проверьте обновления.
store-driver-removes-needed = Это удалит { $name }, необходимый компьютеру.
store-driver-changes-needed = Нужна более новая версия { $name }. Сначала обновите компьютер.
store-driver-replaces = Он занимает место { $name }.
store-driver-downgrade = Это установит более старые версии пакетов.
store-driver-elsewhere = Нужен { $name }, которого нет в Debian.
store-driver-overwrites = Это перезапишет { $file }.
store-driver-diverts = Он отодвигает файлы другого пакета.
store-driver-apt = Установить нельзя: { $why }
store-driver-not-regular = Не удалось передать файл.
store-driver-too-big = Пакет слишком большой.
store-driver-not-same = Это не тот файл, который был показан.
store-driver-snapshot-failed = Не удалось создать снимок.
store-driver-failed = { $name } не установлен и снова удалён.
store-driver-build = Не удалось собрать драйвер для этого компьютера, поэтому он снова удалён.
store-driver-stuck = { $name } установлен лишь частично. Деинсталлируйте его в разделе «Установленные».
store-driver-diverted = { $name } отодвинул системные файлы, поэтому он снова удалён.
store-driver-not-listed = Это не было установлено из файла.
store-driver-other-version = Установленная версия изменилась, поэтому она не удалена.
store-driver-takes-more = Его удаление удалит также { $name }.
store-driver-left = Собственные действия пакета при удалении не выполнились и были пропущены. Некоторые его файлы могли остаться.
polkit-step-driver-take = Чтение пакета драйвера
polkit-step-driver-install = Установить { $name } для всего компьютера из { $file } ({ $code })
polkit-step-driver-remove = Деинсталлировать { $name } со всего компьютера
store-driver-snapshot-name = Перед установкой { $name }
