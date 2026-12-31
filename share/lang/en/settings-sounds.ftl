# Settings page "Sounds" (event sounds), with the names of the sounds and moments from src/common/sounds.rs.

## Page (src/settings/panels/sounds.rs)

# Name of the Settings page about event sounds, in the list and as its heading.
settings-sounds-title = Sounds
# Words a person might type into the Settings search to find the sounds page; separate them with spaces.
settings-sounds-keywords = sound sounds chime startup start up login log in logout shut down shutdown charger plugged unplugged battery alert beep off quiet own custom add file wav ogg mp3
# First choice in each moment's list of sounds: that moment makes no sound.
settings-sounds-off = Off

## Top sentence

# Sentence at the top of the page when no moment makes a sound.
settings-sounds-top-none = Everything is quiet.
# Sentence at the top of the page when every moment makes a sound.
settings-sounds-top-all = All sounds are on.
# Sentence at the top of the page when some moments make a sound; { $n } is how many of the { $total } do.
settings-sounds-top-some =
    { $n ->
        [one] { $n } of { $total } sounds is on. The rest are off.
       *[other] { $n } of { $total } sounds are on. The rest are off.
    }

## Moments and sounds

# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-open = Trindle opening
# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-close = Trindle closing
# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-sunrise = Sunrise
# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-sunset = Sunset
# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-rising = Rising
# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-falling = Falling
# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-alert = Alert
# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-bell = Bell
# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-glass = Glass
# Name of a sound that comes with Trindle, in the lists of sounds.
settings-sounds-name-pop = Pop
# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-login = Logging in
# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-logout = Logging out, restarting and shutting down
# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-plug = Charger plugged in
# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-unplug = Charger unplugged
# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-battery = Battery low
# Name of a moment that can make a sound, as the heading of its line and the name of its list.
settings-sounds-moment-notification = A notification appears
# Heading of the logging out line.
settings-sounds-moment-logout-short = Logging out
# Heading of the notifications line.
settings-sounds-moment-notification-short = Notifications

## Lines and buttons

# Heading and slider name for the volume of the logging in and out sounds.
settings-sounds-volume-coming = Log in and out volume
# Heading and slider name for the volume of notification sounds.
settings-sounds-volume-notifications = Notification volume
# Heading and slider name for the volume of the charger and battery sounds.
settings-sounds-volume-power = Power sound volume
# Name of the round button that plays the sound chosen for a moment, or an added sound.
settings-sounds-hear = Play
# Name of the button that opens a window to add sound files.
settings-sounds-add = Add sound files
# Name of the button that opens the folder where added sounds are kept.
settings-sounds-open-folder = Open sounds folder
# Red words under the add sounds line when the folder could not be opened.
settings-sounds-folder-not-opened = Couldn't open the folder.
# Red words under the add sounds line when the folder for added sounds could not be made.
settings-sounds-folder-not-made = Couldn't make the folder for added sounds.
# Name of the button that plays the sound being added, when one of the same name is already there.
settings-sounds-hear-new = Play new sound
# Name of the button that plays the sound already there, when one of the same name is being added.
settings-sounds-hear-old = Play existing sound
# Heading of the line for adding sounds.
settings-sounds-add-heading = Add sounds
# Name of the minus button that removes a sound added by the person.
settings-sounds-remove = Remove sound
# Heading of the line shown when no sounds have been added.
settings-sounds-none-yet = None added

## Words after a change

# Red words under a moment's line when its chosen sound file is gone.
settings-sounds-gone = That sound is no longer on the computer. Choose a different one.
# Red words under a line when a sound would not play.
settings-sounds-would-not-play = The sound didn't play. Check the speakers in Audio.
# Title of the window for choosing sound files.
settings-sounds-chooser-title = Choose sound files
# Name of the filter in the window for choosing sound files that shows only sounds.
settings-sounds-chooser-filter = Sounds
# Red words under the add sounds line when a chosen file is not a sound; { $name } is the file name.
settings-sounds-not-playable = Trindle can't play { $name } because it doesn't recognise the file type.
# Red words under the add sounds line when a file could not be copied in; { $name } is the file name.
settings-sounds-not-copied = Couldn't copy { $name }.
# Words under the add sounds line after sounds were added; { $n } is how many.
settings-sounds-added =
    { $n ->
        [one] Added { $n } sound
       *[other] Added { $n } sounds
    }
# Red words under the question about a sound of the same name when it could not be replaced; { $name } is the file name.
settings-sounds-not-replaced = Couldn't replace { $name }.
# Words after one sound took the place of the one there; { $name } is the file name.
settings-sounds-replaced-one = Replaced { $name }
# Words after several sounds took the place of the ones there; { $n } of { $total } were done.
settings-sounds-replaced-some = Replaced { $n } of { $total }
# Red words under a sound's line when it could not be removed.
settings-sounds-not-removed = Couldn't remove it.
# Red words under a moment's line when its sound was removed and the moment could not be set back to its own sound.
settings-sounds-not-set-back = Trindle removed the sound, but couldn't restore the default sound for that event.

## Cards

# Title of the card with the sounds for logging in and out and notifications.
settings-sounds-coming-title = Log in and out
# Title of the card with the charger and battery sounds.
settings-sounds-power-title = Power
# Title of the card with the sounds the person added.
settings-sounds-own-title = Own sounds
