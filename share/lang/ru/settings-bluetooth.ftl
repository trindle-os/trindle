# machine translated (Russian), not yet reviewed by a person.

# Said in red under the Bluetooth switch when switching it on failed for no known reason.
settings-bluetooth-on-failed = Не удалось включить Bluetooth. Повторите попытку.

# Said in red under the Bluetooth switch when switching it off failed for no known reason.
settings-bluetooth-off-failed = Не удалось выключить Bluetooth. Повторите попытку.

# Said in red when Bluetooth refuses something because it is not switched on; the first sentence says what could not be done.
settings-bluetooth-cause-not-ready = { $could_not } Bluetooth не включён.

# Said in red when the PIN or number typed was wrong; the first sentence says what could not be done.
# SAFETY: needs a human review before it ships
settings-bluetooth-cause-auth-failed = { $could_not } PIN-код или число не приняты. Попробуйте ещё раз.

# Said in red when the pairing was turned down; the first sentence says what could not be done.
settings-bluetooth-cause-turned-down = { $could_not } Сопряжение отклонено на компьютере или на другом устройстве.

# Said in red when the other device did not answer in time; the first sentence says what could not be done.
settings-bluetooth-cause-timeout = { $could_not } Другое устройство не ответило вовремя. Переведите его в режим сопряжения и попробуйте снова.

# Said in red when the same thing is already being done; the first sentence says what could not be done.
settings-bluetooth-cause-in-progress = { $could_not } Trindle уже выполняет это действие. Подождите немного.

# Said in red when the device did not answer; the first sentence says what could not be done.
settings-bluetooth-cause-no-answer = { $could_not } Устройство не ответило. Проверьте, что оно включено и находится рядом, и попробуйте снова.

# Said in red when the device is not ready to be used; the first sentence says what could not be done.
settings-bluetooth-cause-not-available = { $could_not } Устройство не готово к использованию. Переведите его в режим сопряжения и попробуйте снова.

# The word for the system bus in "The system bus is not available".
settings-bluetooth-the-bus = Системная шина

# Headline of the page while Bluetooth is looked for.
settings-bluetooth-top-looking = Проверка Bluetooth…

# Headline of the page when the Bluetooth service is not running.
settings-bluetooth-top-gone = Bluetooth не работает.

# Headline of the page when Bluetooth is off.
settings-bluetooth-top-off = Bluetooth выключен.

# Headline of the page when Bluetooth is off at a switch or key on the computer itself.
settings-bluetooth-top-hard = Bluetooth выключен переключателем или клавишей на компьютере.

# Headline of the page when the computer has no Bluetooth.
settings-bluetooth-top-none = Нет Bluetooth.

# Headline of the page when the computer has an adapter that Bluetooth has not finished setting up.
settings-bluetooth-top-starting = Bluetooth запускается…

# Headline of the page when the adapter was there a moment ago and has gone.
settings-bluetooth-top-lost = Trindle не находит адаптер Bluetooth.

# Headline of the page when Bluetooth is on and searching.
settings-bluetooth-top-searching = Включён, идёт поиск устройств поблизости…

# Headline of the page when Bluetooth is on and nothing is connected.
settings-bluetooth-top-idle = Включён, но ничего не подключено.

# Headline of the page when Bluetooth is on and devices are connected; the names are already joined into a list.
settings-bluetooth-top-connected =
    { $n ->
        [one] Включён, подключено: { $names }.
        [few] Включён, подключено: { $names }.
        [many] Включён, подключено: { $names }.
       *[other] Включён, подключено: { $names }.
    }

# Heading of the Bluetooth card, of its switch's line, and the name of its switch.
settings-bluetooth-title = Bluetooth

# Heading of the line with the switch that makes this computer visible, and the name of that switch.
settings-bluetooth-visible = Видимость для других

# Heading of the card when Bluetooth is off at a switch on the computer itself.
settings-bluetooth-hard-line = Выключен на самом компьютере

# Heading of the card when the computer has no Bluetooth adapter.
settings-bluetooth-no-adapter = Нет адаптера Bluetooth

# Help text (i button) of that card.
settings-bluetooth-no-adapter-about = Trindle не нашла адаптер Bluetooth. Адаптер, подключённый к разъёму USB, появится сразу.

# Line in that card.
settings-bluetooth-none-found = Не найден

# Line in the no-adapter card while Bluetooth finishes setting up the adapter.
settings-bluetooth-starting = Запуск

# Line in the no-adapter card when the adapter was there a moment ago.
settings-bluetooth-lost = Адаптер не найден

# Small line under it.
settings-bluetooth-lost-sub = Trindle продолжает поиск. Если адаптер не вернётся, перезагрузите компьютер.


# Said in red when this computer could not be made visible to other devices.
settings-bluetooth-visible-failed = Не удалось сделать компьютер видимым для других устройств. Повторите попытку.

# Said in red when this computer could not be hidden from other devices.
settings-bluetooth-hidden-failed = Не удалось скрыть компьютер от других устройств. Повторите попытку.

# Shown on the two device lists while Bluetooth is off.
settings-bluetooth-switch-on-first = Сначала включите Bluetooth.

# Line in the My devices card when nothing is paired.
settings-bluetooth-none-paired = Пока нет сопряжённых

# Heading of the card that lists paired devices.
settings-bluetooth-mine = Сопряжённые устройства

# Line in the Nearby card while the search runs.
settings-bluetooth-looking = Поиск устройств…

# Tip of the button that stops the search.
settings-bluetooth-stop-looking = Остановить поиск

# Heading of the line that starts the search, and tip of its button.
settings-bluetooth-look = Найти устройства

# Heading of the card that lists devices nearby.
settings-bluetooth-nearby = Поблизости

# Said in red when the search could not be stopped.
settings-bluetooth-stop-failed = Не удалось остановить поиск устройств. Повторите попытку.

# Said in red when the search could not be started.
settings-bluetooth-start-failed = Не удалось начать поиск устройств. Повторите попытку.

# Small line of a device that is connected.
settings-bluetooth-connected = Подключено

# Small line of a paired device that is not connected.
settings-bluetooth-not-connected = Не подключено

# Part of a device's small line: its battery level in per cent.
settings-bluetooth-battery = батарея { $n }%

# Tip of the button that pairs a device, and the button of the same name in the pairing question.
# SAFETY: needs a human review before it ships
settings-bluetooth-pair = Сопрячь

# Tip of the button that disconnects a device.
settings-bluetooth-disconnect = Отключить

# Tip of the button that connects a device.
settings-bluetooth-connect = Подключить

# Tip of the bin button that forgets a device.
settings-bluetooth-forget = Убрать устройство

# Said in red when a device could not be disconnected.
settings-bluetooth-disconnect-failed = Не удалось отключить устройство. Повторите попытку.

# Said in red when a device could not be forgotten.
settings-bluetooth-forget-failed = Не удалось удалить устройство. Повторите попытку.

# Shown under a device while it is being paired.
settings-bluetooth-pairing = Сопряжение…

# Said in red when a device could not be paired.
settings-bluetooth-pair-failed = Не удалось выполнить сопряжение с устройством. Повторите попытку.

# Shown under a device while it is being connected.
settings-bluetooth-connecting = Подключение…

# Said in red when a device could not be connected.
settings-bluetooth-connect-failed = Не удалось подключиться к устройству. Повторите попытку.

# Said under a device that paired but could not be set to connect by itself.
settings-bluetooth-not-trusted = Подключено, но в следующий раз устройство не подключится само. Чтобы им пользоваться, подключите его снова.









# Words the settings search looks for on this page (not shown).
settings-bluetooth-keywords = наушники мышь клавиатура сопряжение устройства беспроводной блютуз

# Said in red under the Bluetooth switch when restarting the sound service after Bluetooth came back on failed; $why is the system's own reason.
settings-bluetooth-sound-failed = Не удалось перезапустить звук Bluetooth, поэтому наушники могут звучать хуже до следующего входа. { $why }

# Tooltip of the help button beside the Bluetooth switch.
settings-bluetooth-sound-help = Качество звука в наушниках

# Said in red when a device is no longer in BlueZ's list; the first sentence says what could not be done.
settings-bluetooth-cause-gone = { $could_not } Устройство больше не сохранено. Найдите его снова.

# Said in red when a paired device's saved pairing is refused; the first sentence says what could not be done.
settings-bluetooth-cause-old-pairing = { $could_not } Устройство больше не принимает сохранённое сопряжение. Удалите устройство и сопрягите его заново.

# Said in red under a device that connected and then dropped at once.
settings-bluetooth-dropped = Оно подключилось, затем соединение пропало. Возможно, сохранённое сопряжение устарело.

# Tooltip of the button that forgets a paired device and looks for it afresh.
settings-bluetooth-pair-again = Убрать и сопрячь заново


# Tooltip of the button that opens Help from a failed connection.
settings-bluetooth-more = Подробнее
