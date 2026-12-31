# Settings: the Your plugins page (src/settings/panels/plugins.rs).

## The Your plugins page (src/settings/panels/plugins.rs)

# Name of the Your plugins page, in the page list and as its heading.
settings-plugins-title = Plugins
# Words people may search for to find the Your plugins page, separated by spaces.
settings-plugins-keywords = plugins add-ons extensions installed remove settings
# Red words when the window that asks what a plugin may use could not be opened.
settings-plugins-window-failed = Trindle couldn't open the window that asks what the plugin may use.
# Under About it: the plugin's version number is { $v }.
settings-plugins-version = Version { $v }
# Under About it when the plugin is allowed all it asks: the version is { $v } and { $settled } says what is allowed.
settings-plugins-version-settled = Version { $v }. { $settled }
# Help text of a plugin's card when it asks for nothing: the plugin's name is { $name }.
settings-plugins-asks-nothing = { $name } doesn't ask for anything, so it runs in its own box with nothing allowed.
# Help text of a plugin's card: its name is { $name }, { $list } is what it asks for, { $allowed } of { $asks } are allowed.
settings-plugins-asks-for =
    { $asks ->
        [one] { $name } asks for { $list }. { $allowed } of { $asks } allowed.
       *[other] { $name } asks for { $list }. { $allowed } of { $asks } allowed.
    }
# Heading of the line about a plugin on its card.
settings-plugins-about-it = About
# Tip of the button that changes what a plugin may use.
settings-plugins-change = Change permissions
# Tip of the button that removes a plugin.
settings-plugins-remove = Uninstall plugin
# Red words when a plugin could not be removed.
settings-plugins-not-removed = Couldn't remove it.
# Faint words in an empty typing box whose label is too long to show.
settings-plugins-type-here = Type here
# Note on a plugin's card when the plugin has no settings: its name is { $name }.
settings-plugins-no-settings = { $name } has no settings.
# Note on a plugin's card when none of its settings show now: its name is { $name }.
settings-plugins-no-settings-now = { $name } has no settings to show at the moment.
# Headline of the Your plugins page: how many plugins are installed and { $list } their names.
settings-plugins-installed =
    { $n ->
        [0] No plugins are installed.
        [one] One plugin is installed: { $list }.
       *[other] { $n } plugins are installed: { $list }.
    }
# Heading of the card shown when no plugin is installed.
settings-plugins-group = Installed
# Heading of the line shown when no plugin is installed.
settings-plugins-none = None installed
# Tip of the button at the end of the page's title that opens the Permissions page.
settings-plugins-open-permissions = Open Permissions

## Cards drawn from a plugin's rows file (src/settings/panels/plugin_rows.rs)

# Said at the top of a plugin's card while its service has not yet answered; the plugin's name is {$name}.
settings-plugins-rows-asking = Asking { $name }…
# Said at the top of a plugin's card, and in red under a row, when its service does not answer; the plugin's name is {$name}.
settings-plugins-rows-silent = { $name } isn't responding. Its service may have stopped.
# Said beside a row after the plugin kept the change.
settings-plugins-rows-saved = Saved
# Red words under a row when the plugin's service would not take the change; the plugin's name is {$name}.
settings-plugins-rows-refused = { $name } didn't accept that.
# Red words under a row when the change failed and the plugin gave no reason; the plugin's name is {$name}.
settings-plugins-rows-failed = { $name } couldn't do that.
# Red words under a row when the change failed; the plugin's name is {$name} and the reason it gave is {$why}.
settings-plugins-rows-failed-why = { $name } couldn't do that: { $why }.
settings-plugins-field-failed = Trindle couldn't start the plugin's program.
settings-plugins-list-copy = Copy
settings-plugins-list-remove = Remove
# The button over a plugin's list that opens boxes for a new row.
settings-plugins-list-add = Add
# The button on a row of a plugin's list that opens its words in boxes.
settings-plugins-list-edit = Edit
# The word that keeps what was typed in a plugin's list boxes.
settings-plugins-list-save = Save
# The word that closes a plugin's list boxes without keeping anything.
settings-plugins-list-cancel = Cancel
# Red words under a plugin's list when its own program refused what Add or Edit gave it; the boxes stay filled.
settings-plugins-list-not-taken = The plugin didn't accept that.
# The button beside a plugin's list that opens it in a window of its own, such as Talk's history.
settings-plugins-window-open = Open
# The button at the top of a plugin's list window that closes it.
settings-plugins-window-close = Close
# The faint words in the box at the top of a plugin's list window that narrows its rows.
settings-plugins-window-search = Search
# Said in a plugin's list window when the list has no rows.
settings-plugins-window-empty = Nothing yet
# Said in a plugin's list window when no row holds what was searched for.
settings-plugins-window-no-match = No matches
# Under the rows of a plugin's list window when more match than are drawn: { $shown } rows drawn of { $all } that match.
settings-plugins-window-count = { $shown } of { $all }
