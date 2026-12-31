# Settings, Bluetooth page: the adapter, pairing, connecting and forgetting devices.

## Bluetooth page (src/settings/panels/bluetooth.rs)

# Said in red under the Bluetooth switch when switching it on failed for no known reason.
settings-bluetooth-on-failed = Couldn't switch on Bluetooth. Try again.
# Said in red under the Bluetooth switch when switching it off failed for no known reason.
settings-bluetooth-off-failed = Couldn't switch off Bluetooth. Try again.
# Said in red when Bluetooth refuses something because it is not switched on; the first sentence says what could not be done.
settings-bluetooth-cause-not-ready = { $could_not } Bluetooth isn't switched on.
# Said in red when the PIN or number typed was wrong; the first sentence says what could not be done.
settings-bluetooth-cause-auth-failed = { $could_not } The PIN or number is incorrect. Try again.
# Said in red when the pairing was turned down; the first sentence says what could not be done.
settings-bluetooth-cause-turned-down = { $could_not } The pairing was rejected on the computer or the other device.
# Said in red when the other device did not answer in time; the first sentence says what could not be done.
settings-bluetooth-cause-timeout = { $could_not } The other device didn't answer in time. Put it in pairing mode, then try again.
# Said in red when the same thing is already being done; the first sentence says what could not be done.
settings-bluetooth-cause-in-progress = { $could_not } Trindle is already doing that. Wait for it to finish.
# Said in red when the device did not answer; the first sentence says what could not be done.
settings-bluetooth-cause-no-answer = { $could_not } The device didn't answer. Check it is switched on and nearby, then try again.
# Said in red when the device is not ready to be used; the first sentence says what could not be done.
settings-bluetooth-cause-not-available = { $could_not } The device isn't ready to use. Put it in pairing mode, then try again.
# The word for the system bus in "The system bus is not available".
settings-bluetooth-the-bus = The system bus
# Headline of the page while Bluetooth is looked for.
settings-bluetooth-top-looking = Checking Bluetooth…
# Headline of the page when the Bluetooth service is not running.
settings-bluetooth-top-gone = Bluetooth isn't running.
# Headline of the page when Bluetooth is off.
settings-bluetooth-top-off = Bluetooth is off.
# Headline of the page when Bluetooth is off at a switch or key on the computer itself.
settings-bluetooth-top-hard = Bluetooth is switched off by a switch or key on the computer.
# Headline of the page when the computer has no Bluetooth.
settings-bluetooth-top-none = No Bluetooth.
# Headline of the page when the computer has an adapter that Bluetooth has not finished setting up.
settings-bluetooth-top-starting = Bluetooth is starting…
# Headline of the page when the adapter was there a moment ago and has gone.
settings-bluetooth-top-lost = Trindle can't find the Bluetooth adapter.
# Headline of the page when Bluetooth is on and searching.
settings-bluetooth-top-searching = On and looking for devices…
# Headline of the page when Bluetooth is on and nothing is connected.
settings-bluetooth-top-idle = On, but nothing is connected.
# Headline of the page when Bluetooth is on and devices are connected; the names are already joined into a list.
settings-bluetooth-top-connected =
    { $n ->
        [one] On, and { $names } is connected.
       *[other] On, and { $names } are connected.
    }
# Heading of the Bluetooth card, of its switch's line, and the name of its switch.
settings-bluetooth-title = Bluetooth
# Heading of the line with the switch that makes this computer visible, and the name of that switch.
settings-bluetooth-visible = Visible to others
# Heading of the card when Bluetooth is off at a switch on the computer itself.
settings-bluetooth-hard-line = Switched off on the computer
# Heading of the card when the computer has no Bluetooth adapter.
settings-bluetooth-no-adapter = No Bluetooth adapter
# Help text (i button) of that card.
settings-bluetooth-no-adapter-about = Trindle couldn't find a Bluetooth adapter. An adapter plugged into a USB socket is detected immediately.
# Line in that card.
settings-bluetooth-none-found = None found
# Line in the no-adapter card while Bluetooth finishes setting up the adapter.
settings-bluetooth-starting = Starting up
# Line in the no-adapter card when the adapter was there a moment ago.
settings-bluetooth-lost = Can't find the adapter
# Small line under it.
settings-bluetooth-lost-sub = Trindle keeps searching. If the adapter is still missing, restart the computer.
# Said in red when this computer could not be made visible to other devices.
settings-bluetooth-visible-failed = Couldn't make the computer visible to other devices. Try again.
# Said in red when this computer could not be hidden from other devices.
settings-bluetooth-hidden-failed = Couldn't hide the computer from other devices. Try again.
# Shown on the two device lists while Bluetooth is off.
settings-bluetooth-switch-on-first = Switch on Bluetooth first.
# Line in the My devices card when nothing is paired.
settings-bluetooth-none-paired = None paired yet
# Heading of the card that lists paired devices.
settings-bluetooth-mine = Paired devices
# Line in the Nearby card while the search runs.
settings-bluetooth-looking = Looking for devices…
# Tip of the button that stops the search.
settings-bluetooth-stop-looking = Stop searching
# Heading of the line that starts the search, and tip of its button.
settings-bluetooth-look = Search for devices
# Heading of the card that lists devices nearby.
settings-bluetooth-nearby = Nearby
# Said in red when the search could not be stopped.
settings-bluetooth-stop-failed = Couldn't stop looking for devices. Try again.
# Said in red when the search could not be started.
settings-bluetooth-start-failed = Couldn't look for devices. Try again.
# Small line of a device that is connected.
settings-bluetooth-connected = Connected
# Small line of a paired device that is not connected.
settings-bluetooth-not-connected = Not connected
# Part of a device's small line: its battery level in per cent.
settings-bluetooth-battery = battery { $n }%
# Tip of the button that pairs a device, and the button of the same name in the pairing question.
settings-bluetooth-pair = Pair
# Tip of the button that disconnects a device.
settings-bluetooth-disconnect = Disconnect
# Tip of the button that connects a device.
settings-bluetooth-connect = Connect
# Tip of the minus button that removes a device.
settings-bluetooth-forget = Remove device
# Said in red when a device could not be disconnected.
settings-bluetooth-disconnect-failed = Couldn't disconnect the device. Try again.
# Said in red when a device could not be forgotten.
settings-bluetooth-forget-failed = Couldn't remove the device. Try again.
# Shown under a device while it is being paired.
settings-bluetooth-pairing = Pairing…
# Said in red when a device could not be paired.
settings-bluetooth-pair-failed = Couldn't pair the device. Try again.
# Shown under a device while it is being connected.
settings-bluetooth-connecting = Connecting…
# Said in red when a device could not be connected.
settings-bluetooth-connect-failed = Couldn't connect to the device. Try again.
# Said under a device that paired but could not be set to connect by itself.
settings-bluetooth-not-trusted = Connected, but the device won't connect automatically next time. Connect it again to use it.
# Words the settings search looks for on this page (not shown).
settings-bluetooth-keywords = headphones mouse keyboard pair devices wireless

# Said in red under the Bluetooth switch when restarting the sound service after Bluetooth came back on failed; $why is the system's own reason.
settings-bluetooth-sound-failed = Couldn't restart Bluetooth sound, so headphones may sound worse until the next login. { $why }
# Tooltip of the help button beside the Bluetooth switch.
settings-bluetooth-sound-help = Headphone sound quality
# Said in red when a device is no longer in BlueZ's list; the first sentence says what could not be done.
settings-bluetooth-cause-gone = { $could_not } The device is no longer saved. Look for it again.
# Said in red when a paired device's saved pairing is refused; the first sentence says what could not be done.
settings-bluetooth-cause-old-pairing = { $could_not } The device no longer accepts the saved pairing. Remove the device and pair it again.
# Said in red under a device that connected and then dropped at once.
settings-bluetooth-dropped = It connected, then lost the connection. The saved pairing may be out of date.
# Tooltip of the button that removes a paired device and looks for it afresh.
settings-bluetooth-pair-again = Remove and pair again
# Tooltip of the button that opens Help from a failed connection.
settings-bluetooth-more = More information
