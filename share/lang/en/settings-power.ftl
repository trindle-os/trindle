# Settings page "Power": battery, power mode, screen dimming and locking, PIN, log out and shut down; also the PIN time names from src/common/pin.rs.

## Page (src/settings/panels/power.rs)

# Name of the Settings page about power, in the list and as its heading.
settings-power-title = Power
# Words a person might type into the Settings search to find the power page; separate them with spaces.
settings-power-keywords = battery suspend sleep shut down restart log out screen off idle dim lock password pin keypad caffeine keep awake charge charging limit 80 battery health

## Times in the lists

# Choice in a list of how long to wait.
settings-power-time-never = Never
# Choice in a list of how long to wait.
settings-power-time-1m = 1 minute
# Choice in a list of how long to wait.
settings-power-time-2m = 2 minutes
# Choice in a list of how long to wait.
settings-power-time-5m = 5 minutes
# Choice in a list of how long to wait.
settings-power-time-10m = 10 minutes
# Choice in a list of how long to wait.
settings-power-time-15m = 15 minutes
# Choice in a list of how long to wait.
settings-power-time-30m = 30 minutes
# Choice in a list of how long to wait.
settings-power-time-45m = 45 minutes
# Choice in a list of how long to wait.
settings-power-time-1h = 1 hour
# Choice in a list of how long to wait.
settings-power-time-90m = 1½ hours
# Choice in a list of how long to wait.
settings-power-time-2h = 2 hours
# Choice in the lock after list: lock at no other time than when the computer sleeps.
settings-power-time-only-sleep = Only when it sleeps

## Session buttons and lid

# Heading of the line, and name of its round button, that suspends the computer.
settings-power-suspend = Sleep
# Heading of the line, and name of its round button, that restarts the computer.
settings-power-restart = Restart
# Heading of the line, and name of its round button, that shuts the computer down.
settings-power-shut-down = Shut down
# Choice in the list of what closing the lid does: the computer sleeps.
settings-power-lid-sleep = Sleep
# Choice in the list of what closing the lid does: the computer hibernates.
settings-power-lid-hibernate = Hibernate
# Choice in the list of what closing the lid does: the screen locks.
settings-power-lid-lock = Lock screen
# Choice in the list of what closing the lid does: nothing.
settings-power-lid-nothing = Nothing
# Choice in the list of what closing the lid does: the computer shuts down.
settings-power-lid-shut-down = Shut down

## Idle timers

# Heading of an idle timer line, and the name of its lists.
settings-power-timer-dim = Dim after
# Heading of an idle timer line, and the name of its lists.
settings-power-timer-clock = Clock after
# Heading of an idle timer line, and the name of its lists.
settings-power-timer-off = Screen off after
# Heading of an idle timer line, and the name of its lists.
settings-power-timer-suspend = Sleep after

## Warnings and states

# Red words under the keep the screen awake switch when turning it on could not be saved.
settings-power-no-awake = Trindle couldn't save the choice, so it couldn't keep the screen awake. Try again.
# Red words under the keep the screen awake switch when turning it off could not be saved.
settings-power-no-sleep = Trindle couldn't save the choice, so the screen stays awake. Try again.
# Name of the power mode that saves the battery.
settings-power-profile-saver = Battery saver
# Name of the balanced power mode.
settings-power-profile-balanced = Balanced
# Name of the power mode that favours speed.
settings-power-profile-performance = Performance
# What the battery is doing: charging.
settings-power-state-charging = Charging
# What the battery is doing: running on its own charge.
settings-power-state-battery = On battery
# What the battery is doing: empty.
settings-power-state-empty = Empty
# What the battery is doing: full.
settings-power-state-full = Full
# What the battery is doing: the charger is in but it is not charging.
settings-power-state-plugged = Plugged in, not charging
# Time left on the battery; { $h } hours and { $m } minutes. The h and min are short for hours and minutes.
settings-power-hours-minutes = { $h } h { $m } min
# Time left on the battery when under an hour; { $m } minutes. The min is short for minutes.
settings-power-minutes = { $m } min

## Top sentence

# Sentence at the top of the page on a computer with no battery.
settings-power-top-no-battery = Plugged in. No battery.
# Sentence at the top of the page on a computer with no battery; { $mode } is the power mode.
settings-power-top-no-battery-mode = Plugged in, in { $mode } mode. No battery.
# Sentence at the top of the page while charging; { $percent } is how full.
settings-power-top-charging = Charging, { $percent }%.
# Sentence at the top of the page while charging; { $percent } is how full and { $left } how long until full.
settings-power-top-charging-left = Charging, { $percent }%, full in { $left }.
# Sentence at the top of the page when the battery is full.
settings-power-top-full = The battery is full.
# Sentence at the top of the page when plugged in but not charging; { $percent } is how full.
settings-power-top-plugged = Plugged in at { $percent }%, not charging.
# Sentence at the top of the page on battery; { $percent } is how full.
settings-power-top-battery = Battery at { $percent }%.
# Sentence at the top of the page on battery; { $percent } is how full and { $left } how long is left.
settings-power-top-battery-left = Battery at { $percent }%, about { $left } left.
# Sentence at the top of the page while the battery is being read.
settings-power-top-looking = Checking the battery…

## Power mode and battery card

# Red words under the power mode line when the mode could not be changed.
settings-power-mode-failed = Couldn't change the power mode. Try again.
# Heading of the power mode line, and the name of its list.
settings-power-mode = Power mode
# Said under a line after its choice was kept.
settings-power-saved = Saved
# Name of the list of battery levels to warn at.
settings-power-warn-name = Warn at
# Heading of the line for the battery warning.
settings-power-warn = Warn at
# Choice in the list of battery levels: never warn.
settings-power-never = Never
# Heading of the line, and name of its switch, for stopping charging at 80%.
settings-power-limit = Stop charging at 80%
# Title of the battery card on a laptop.
settings-power-card-battery = Battery
# Title of the battery card when there is no battery picture and no power modes.
settings-power-card-looking-after = Battery care
# Words under the charge limit line while the password window is open.
settings-power-limit-waiting = Waiting for the password…
# Words under the charge limit line after charging was limited to 80%.
settings-power-limit-on = Stops at 80%
# Words under the charge limit line after the limit was removed.
settings-power-limit-off = Charges to full

## Screen cards

# Heading of the keep the screen awake line, and name of its switch.
settings-power-awake = Keep awake
# Title of the card about dimming and the moving clock.
settings-power-screen-title = Screen
# Title of the card about turning the screen off and sleeping.
settings-power-sleep-title = Screen off and sleep
# Heading of the line for what closing the lid does.
settings-power-lid = Lid closed

## Battery or charger captions

# Caption above a list that applies while the laptop runs on its battery.
settings-power-when-battery = On battery
# Caption above a list that applies while the laptop is plugged in.
settings-power-when-charger = Plugged in
# Name of a list that applies on battery; { $title } is the name of its line.
settings-power-named-battery = { $title }: on battery
# Name of a list that applies while plugged in; { $title } is the name of its line.
settings-power-named-charger = { $title }: plugged in

## Locking

# Heading of the lock the screen line, and name of its switch.
settings-power-lock = Lock screen
# Heading of the lock after line, and the name of its list.
settings-power-lock-after-name = Lock after
# Heading of the line, and name of its switch, for locking when the computer sleeps.
settings-power-lock-sleep = Lock on sleep
# Heading of the line, and name of its button, that locks the screen now.
settings-power-lock-now = Lock now
# Red words under the lock now line when the lock screen would not start.
settings-power-lock-now-failed = Trindle couldn't start the lock screen. Try again.
# Title of the locking card.
settings-power-lock-title = Locking

## PIN

# Heading of the line for adding a PIN.
settings-power-pin-add = Also unlock with PIN
# Heading of the line, and name of its list, for how long a PIN works after the screen locks.
settings-power-pin-works-name = PIN works for
# Name of the minus button that stops using a PIN.
settings-power-pin-stop = Remove PIN
# Heading of the line shown when a PIN is kept.
settings-power-pin-kept = A PIN is set
# Placeholder of the box for typing a new PIN.
settings-power-pin-new = New PIN
# Name of the button that keeps the PIN typed.
settings-power-pin-keep = Save PIN
# Placeholder of the box for typing your account password before a PIN is saved.
settings-power-pin-password = Password
# Red words under the PIN box when no password was typed.
settings-power-pin-need-password = Type the password first, then save the PIN.
# Red words under the PIN box when the password typed was wrong.
settings-power-pin-wrong-password = Incorrect password, so the PIN wasn't saved. Try again.
# Red words under the PIN line when the PIN could not be removed.
settings-power-pin-not-removed = Couldn't remove the PIN, so it still unlocks the screen. Try again.
# Red words under the PIN box when it is not the right length; { $n } is how many digits a PIN has.
settings-power-pin-digits =
    { $n ->
        [one] Use { $n } digit.
       *[other] Use { $n } digits.
    }

## Session

# Heading of the log out line, and name of its round button.
settings-power-log-out = Log out
# Title of the card with log out, suspend, restart and shut down.
settings-power-session-title = Session
# Heading of the line, and name of its switch, for showing the boot menu as the computer starts.
settings-power-boot-menu = Show boot menu
# Red words under a session button when the system bus is not there.
settings-power-no-bus = Can't reach the system service.
# Red words under a session button when the computer would not do it.
settings-power-would-not = Couldn't finish the action. Try again.

## Pictures

# Spoken description of the battery picture while the battery is being read.
settings-power-art-looking-tip = Checking the battery.
# Spoken description of the battery picture; { $percent } is how full and { $state } what it is doing, such as Charging.
settings-power-art-tip = Battery at { $percent }%. { $state }
# Word drawn in the empty battery picture while the battery is being read.
settings-power-art-looking = Loading
# Word drawn under the battery figure when its state is not known.
settings-power-art-battery = Battery
# Words drawn in the battery picture: { $left } is the time left and { $state } is either empty or full.
settings-power-art-left =
    { $state ->
        [empty] { $left } to empty
       *[full] { $left } to full
    }
# Spoken description of the battery range bar when there is no warning; { $top } is the percent it charges to.
settings-power-limits-tip = Charges to { $top }%, no warning.
# Spoken description of the battery range bar; { $top } is the percent it charges to and { $warn } where a warning comes.
settings-power-limits-tip-warn = Charges to { $top }%, with a warning at { $warn }%.

## PIN times (src/common/pin.rs)

# A length of time in the list of how long a PIN works, in minutes; { $n } is the number.
settings-power-pin-minutes =
    { $n ->
        [one] { $n } minute
       *[other] { $n } minutes
    }
# A length of time in the list of how long a PIN works, in whole hours; { $n } is the number.
settings-power-pin-hours =
    { $n ->
        [one] { $n } hour
       *[other] { $n } hours
    }
# A length of time in the list of how long a PIN works, in hours and minutes; { $hours } and { $minutes } are the two parts already written out, such as 1 hour and 15 minutes.
settings-power-pin-hours-minutes = { $hours } { $minutes }
# Name of the switch for compressed memory, which lets a computer with little memory hold more before it slows.
settings-power-zram = Compressed memory
