# Settings page "Keyboard and mouse": layouts, Caps Lock, changed keys, programs' keyboards, game controllers, mouse and touchpad. The names of keys that a person types (Escape, Ctrl, Caps Lock) are read by the program and are not here.

## Page (src/settings/panels/keyboard.rs)

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = Keyboard and mouse
# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = layout language typing caps lock on-screen keyboard button ring mouse touchpad trackpad pointer speed tap click scroll wheel slower faster natural left handed plugin shortcut keys remap change swap ctrl escape super alt mac side buttons tapped held made by programs keyd

## Top sentence

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = Typing in { $layout }.
# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = Alt and Shift switch to { $layout }.
# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Caps Lock has no function.
# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Caps Lock is { $key }.
# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = another Ctrl
# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape
# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Backspace
# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = The list of keyboard layouts is missing.
# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = Keyboard
# Heading of the line in that card.
settings-keyboard-no-list-heading = The keyboard layout list isn't available
# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = To install it, run: sudo apt install xkb-data
# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
        [one] One key or button is changed.
       *[other] { $n } keys and buttons are changed.
    }

## Layout

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = Layout
# Heading of the layout line, and the name of its list.
settings-keyboard-layout = Layout
# Heading of the variant line, and the name of its list.
settings-keyboard-variant = Variant
# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = Standard
# First choice in the list of second layouts: no second layout.
settings-keyboard-none = None
# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = Switch to
# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = In use now

## Other keys

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Caps Lock
# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = Another Ctrl
# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape
# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Backspace
# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = Nothing
# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = Caps Lock key
# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = Ring keyboard button
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = Bar keyboard button
# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = Other keys

## Keys and buttons

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = A program can't change it.
# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = Press the key or mouse button to change.
# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = No key pressed, so nothing was added.
# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = Type the key to use instead, such as Escape or Ctrl+C, or type Nothing.
# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = Trindle couldn't tell which key that was. Choose the key from the list instead.
# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = Every keyboard and mouse
# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = Overridden by a change below
# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = Change { $key } on
# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = Change { $key } to
# Name of the minus button that takes a change away.
settings-keyboard-take-away = Remove change
# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = Line { $n } was ignored: { $why }
# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = Couldn't read the changed keys
# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = Keys work as normal until Trindle can read the changes. { $why }
# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = Couldn't save the change because the changed keys couldn't be read. Nothing was changed.
# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = Key or button
# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = Press a key or button
# Heading of the line for changing a key or button.
settings-keyboard-keys-add = Change a key
# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = { $key } has already been changed.
# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = Keys and buttons
# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = Any key or mouse button can do something else. It can become another key or button, or keys pressed together such as Ctrl+C, or keys pressed one after another such as H, I. It can also do nothing, or do one thing when tapped and another when held, such as Escape when tapped and Ctrl when held. It works everywhere, starting from the login screen. Ctrl, Alt and an F key always open a text console, and typing trindle-settings --keys default there restores every key.

## Ready-made swaps

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = Swap Ctrl and Caps Lock
# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Caps Lock: tap Escape, hold Ctrl
# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = Swap Escape and Caps Lock
# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = Swap Alt and Super, as on a Mac keyboard
# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = The mouse's side buttons copy and paste

## Programs' keyboards and mice

# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
settings-keyboard-made-switch = Trust { $name }
# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = None so far
# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = Program-made devices
# Words behind the i of that card.
settings-keyboard-made-about = Remapping tools and game launchers can make their own keyboard or mouse. Their keys and clicks can type and play, but can't press protected buttons, such as Shut down or Allow, or answer a question meant for the person at the computer. Switch one on to allow it to press protected buttons too. Questions that ask for a password or a phone's yes still accept only the computer's own keyboard, mouse or touchpad, wired or Bluetooth.

## Game controllers

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = Controller { $vendor }:{ $product }
# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $name } on { $title }
# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = { $title } actions
# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = Swap A and B
# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = Swap X and Y
# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = Reverse right stick

## Plugin shortcuts

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = Plugin shortcuts
# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } isn't used: { $why }
# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = Keys for { $label }

## The screenshot and the shortcut list

# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = Screenshots, reports and shortcuts
# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = Take a screenshot
# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = Show shortcuts
# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = Take a screenshot now
# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = Report a problem or give feedback
# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = Report a problem or give feedback now
# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = Show the list now

## Restarting the desktop

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = Restart the desktop
# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = Restart the ring and helpers
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = Restart the bar and helpers
# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = Restart everything
# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = Keys for { $label }
# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = Restart now, keeping open windows
# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = Ask, then restart everything
# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = Restarted
# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = Another shortcut already uses { $keys }.
# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = Couldn't save. { $why }

## Mouse and touchpad

# Title of the mouse card.
settings-keyboard-mouse-title = Mouse
# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = Pointer speed
# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = Scroll speed
# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = Natural scrolling
# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = Left-handed
# Heading and switch name for the clicking helper.
settings-keyboard-clicker = Clicking aid
# Title of the touchpad card.
settings-keyboard-touchpad-title = Touchpad
# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = Tap to click
# Heading of the switch that lets a finger landing again just after a tap drag what was tapped.
settings-keyboard-tap-drag = Drag after a tap
# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = Off while typing
# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = Slower
# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = Normal
# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = Faster

## USB ports

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = USB ports
# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } Trindle also couldn't undo the change: { $undo }

## Key and mouse button names, as shown (the typed forms stay English in the file)

settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = Minus
settings-keyboard-key-equals = Equals
settings-keyboard-key-backspace = Backspace
settings-keyboard-key-tab = Tab
settings-keyboard-key-left-bracket = Left bracket
settings-keyboard-key-right-bracket = Right bracket
settings-keyboard-key-enter = Enter
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = Semicolon
settings-keyboard-key-apostrophe = Apostrophe
settings-keyboard-key-grave = Grave
settings-keyboard-key-shift = Shift
settings-keyboard-key-backslash = Backslash
settings-keyboard-key-comma = Comma
settings-keyboard-key-full-stop = Full stop
settings-keyboard-key-slash = Slash
settings-keyboard-key-right-shift = Right Shift
settings-keyboard-key-keypad-star = Keypad star
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = Space
settings-keyboard-key-caps-lock = Caps Lock
settings-keyboard-key-num-lock = Num Lock
settings-keyboard-key-scroll-lock = Scroll Lock
settings-keyboard-key-keypad-minus = Keypad minus
settings-keyboard-key-keypad-plus = Keypad plus
settings-keyboard-key-keypad-full-stop = Keypad full stop
settings-keyboard-key-extra-backslash = Extra backslash
settings-keyboard-key-keypad-enter = Keypad Enter
settings-keyboard-key-right-ctrl = Right Ctrl
settings-keyboard-key-keypad-slash = Keypad slash
settings-keyboard-key-print-screen = Print Screen
settings-keyboard-key-right-alt = Right Alt
settings-keyboard-key-home = Home
settings-keyboard-key-up = Up arrow
settings-keyboard-key-page-up = Page Up
settings-keyboard-key-left = Left arrow
settings-keyboard-key-right = Right arrow
settings-keyboard-key-end = End
settings-keyboard-key-down = Down arrow
settings-keyboard-key-page-down = Page Down
settings-keyboard-key-insert = Insert
settings-keyboard-key-delete = Delete
settings-keyboard-key-mute = Mute
settings-keyboard-key-volume-down = Volume down
settings-keyboard-key-volume-up = Volume up
settings-keyboard-key-power = Power
settings-keyboard-key-keypad-equals = Keypad equals
settings-keyboard-key-pause = Pause
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = Right Super
settings-keyboard-key-menu = Menu
settings-keyboard-key-stop = Stop
settings-keyboard-key-undo = Undo
settings-keyboard-key-copy = Copy
settings-keyboard-key-paste = Paste
settings-keyboard-key-find = Find
settings-keyboard-key-cut = Cut
settings-keyboard-key-help = Help
settings-keyboard-key-calculator = Calculator
settings-keyboard-key-sleep = Sleep
settings-keyboard-key-mail = Mail
settings-keyboard-key-back = Back
settings-keyboard-key-forward = Forward
settings-keyboard-key-next-track = Next track
settings-keyboard-key-play-pause = Play or pause
settings-keyboard-key-previous-track = Previous track
settings-keyboard-key-stop-playing = Stop playing
settings-keyboard-key-home-page = Home page
settings-keyboard-key-brightness-down = Brightness down
settings-keyboard-key-brightness-up = Brightness up
settings-keyboard-key-left-click = Left click
settings-keyboard-key-right-click = Right click
settings-keyboard-key-middle-click = Middle click
settings-keyboard-key-back-button = Back button
settings-keyboard-key-forward-button = Forward button
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = Keypad { $digit }
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = Button { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = Key { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = { $tap } when tapped, { $hold } when held
