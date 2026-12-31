# The ring's quick pages: sound, Bluetooth, Wi-Fi, brightness, clipboard, notifications and battery, opened from the round buttons in the ring. Part of the ring's own words (see ring.ftl).

## Quick pages (src/ring/quick/)

# Tip of the pin button on a clipboard or notification item that is not pinned: keeps it for good.
ring-quick-pin = Pin to keep
# Tip of the pin button on a clipboard or notification item that is pinned.
ring-quick-unpin = Unpin
# Tip of the minus button that removes one clipboard item or notification; it asks twice.
ring-quick-forget-one = Remove item
# Tip of the minus button that removes everything on the page except what is pinned; it asks twice.
ring-quick-forget-all = Remove all but pinned
# Name of the volume slider for the speakers on the sound page.
ring-quick-speakers = Speakers
# Name of the volume slider for the microphone on the sound page.
ring-quick-microphone = Microphone
# Tip of the battery page button for the power profile that saves the battery.
ring-quick-profile-saver = Battery saver
# Tip of the battery page button for the balanced power profile.
ring-quick-profile-balanced = Balanced
# Tip of the battery page button for the power profile that favours speed.
ring-quick-profile-performance = Performance
# Heading of the sound page.
ring-quick-title-sound = Sound
# Heading of the Bluetooth page.
ring-quick-title-bluetooth = Bluetooth
# Heading of the Wi-Fi page.
ring-quick-title-wifi = Wi-Fi
# Heading of the brightness page.
ring-quick-title-brightness = Brightness
# Heading of the clipboard page.
ring-quick-title-clipboard = Clipboard
# Heading of the notifications page.
ring-quick-title-notifications = Notifications
# Title of the panel in the ring's middle that lists every tray icon.
ring-quick-title-tray = Tray icons
# Heading of the shortcut list page, opened with Super and K.
ring-quick-title-shortcuts = Shortcuts
# Heading of the battery page.
ring-quick-title-battery = Battery
# Tip of the round button at the top of a quick page that opens the matching page in Settings.
ring-quick-more-settings = More in Settings
# Screen reader name of the brightness slider.
ring-quick-brightness-slider = Screen brightness
# Tip of the button that turns a muted sound back on.
ring-quick-sound-on = Unmute
# Button on the Sound page that plays a short tune through the speakers, and its label.
ring-quick-test-speakers = Test speakers
# What the microphone's level bar shows, for the screen reader.
ring-quick-mic-level = Microphone level
# Tip of the button that mutes the sound.
ring-quick-mute = Mute
# Name of the Bluetooth switch, and the label beside it, at the top of the Bluetooth page.
ring-quick-bt-switch = Bluetooth
# Line on the Bluetooth page when Bluetooth is switched off.
ring-quick-bt-off = Bluetooth is off
# Line on the Bluetooth page while it looks for devices and none is found yet.
ring-quick-bt-searching = Searching… Put the device into pairing mode.
# Tip of the button beside a connected Bluetooth device that disconnects it.
ring-quick-bt-disconnect = Disconnect
# Tip of the button beside a paired Bluetooth device that connects it.
ring-quick-bt-connect = Connect
# Tip of the button beside a new Bluetooth device that pairs and connects it.
ring-quick-bt-pair = Pair and connect
# Name used for a Bluetooth device that has no name of its own.
ring-quick-bt-device = Bluetooth device
# Line under the Bluetooth page while pairing with a device.
ring-quick-bt-pairing = Pairing with { $name }…
# Line under the Bluetooth page while connecting a device.
ring-quick-bt-connecting = Connecting { $name }…
# Line under the Bluetooth page while disconnecting a device.
ring-quick-bt-disconnecting = Disconnecting { $name }…
# Line under the Bluetooth page when connecting or disconnecting did not work.
ring-quick-bt-failed = Couldn't connect. Check the device is switched on and nearby.
# Line under the Bluetooth page when pairing failed because the codes were not accepted.
ring-quick-bt-codes = Couldn't pair. The codes didn't match.
# Line under the Bluetooth page when pairing failed.
ring-quick-bt-not-paired = Couldn't pair. Check the device is in pairing mode and nearby.
# Line under the Bluetooth page when pairing worked but connecting did not.
ring-quick-bt-paired-not-connected = Paired, but couldn't connect. Try again shortly.
# Button in the ring that gives up a question about pairing or joining.
ring-quick-cancel = Cancel
# Name of the Wi-Fi switch, and the label beside it, at the top of the Wi-Fi page.
ring-quick-wifi-switch = Wi-Fi
# Line on the Wi-Fi page when Wi-Fi is switched off.
ring-quick-wifi-off = Wi-Fi is off
# Line on the Wi-Fi page while it looks for networks.
ring-quick-wifi-looking = Looking for networks…
# Tip of the button beside the Wi-Fi network in use that leaves it.
ring-quick-wifi-disconnect = Disconnect
# Tip of the button beside a Wi-Fi network that joins it.
ring-quick-wifi-connect = Connect
# Typing box for the password of a Wi-Fi network, shown quietly while empty.
ring-quick-wifi-password-box = Password
# Button in the ring that joins a Wi-Fi network with the typed password.
ring-quick-wifi-join = Join
# Line under the Wi-Fi page while joining a network.
ring-quick-wifi-joining = Joining { $ssid }…
# Line under the Wi-Fi page when joining failed and the system gave no reason.
ring-quick-wifi-failed = Couldn't join. Try again.
# Line under the Wi-Fi page when joining ran out of time.
ring-quick-wifi-timed-out = Timed out.
# Line under the Wi-Fi page when the router refused the connection.
ring-quick-wifi-refused = Rejected by the router.
# Line under the Wi-Fi page when the network was not heard or too faint.
ring-quick-wifi-weak = Signal too weak.
# Line under the Wi-Fi page when leaving the network did not work.
ring-quick-wifi-leave-failed = Couldn't disconnect. Try again.
# Line on the battery page when the computer has no battery.
ring-quick-battery-none = No battery
# Line under a quick page when the screen has no brightness control.
ring-quick-brightness-fixed = Brightness can't be changed from the ring
# Line on the clipboard page when nothing has been copied yet.
ring-quick-clip-empty = Nothing copied
# Line on the clipboard page for a copied picture.
ring-quick-clip-picture = A picture
# Tip of the button that copies a clipboard item again.
ring-quick-clip-again = Copy again
# Typing box at the top of the clipboard page that filters the items, shown quietly while empty.
ring-quick-clip-filter = Filter
# Line on the notifications page when nothing has been said yet.
ring-quick-notes-empty = No notifications
# Tip of the button on one notification's page that goes back to the list.
ring-quick-notes-back = Back to all notifications
# Tip of the copy button for a moment after it was pressed.
ring-quick-copied = Copied
# Tip of the button on a crash notification that copies its details for an assistant.
ring-quick-copy-assistant = Copy for an assistant
# Line on the battery page while charging, with the time until full.
ring-quick-charging-full = Charging: full in about { $time }
# Line on the battery page while charging, when the time is not known.
ring-quick-charging = Charging
# Line on the battery page on battery, with the time left and the power in watts.
ring-quick-on-battery-left = On battery power. About { $time } left, using { $rate } W.
# Line on the battery page on battery, when the time is not known.
ring-quick-on-battery = On battery
# Line on the battery page when the battery is full.
ring-quick-full = Fully charged
# Line on the battery page when plugged in and not charging.
ring-quick-plugged = Plugged in, not charging
# Line on the battery page about how much charge the battery still holds. The health is good, worn, or something else for worn out.
ring-quick-health =
    { $how ->
        [good] The battery is in good health. It can now store { $capacity }% of the charge it could when new.
        [worn] The battery is worn. It can now store { $capacity }% of the charge it could when new.
       *[old] The battery is worn out, so it's time for a new one. It can now store { $capacity }% of the charge it could when new.
    }
# Line on the battery page about how many times the battery has been charged.
ring-quick-cycles =
    { $cycles ->
        [one] Charged { $cycles } time.
       *[other] Charged { $cycles } times.
    }
# Tip of the button that turns notifications off.
ring-quick-notes-on = Notifications on. Switch them off
# Tip of the button that turns notifications back on.
ring-quick-notes-off = Notifications off. Switch them on
# A time of under an hour on the battery page.
ring-quick-minutes = { $m } min
# A time of whole hours on the battery page.
ring-quick-hours = { $h } h
# A time of hours and minutes on the battery page.
ring-quick-hours-minutes = { $h } h { $m } min
