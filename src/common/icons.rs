//! One icon for each action, named here and nowhere else in Trindle, so an act looks the same wherever it is offered and an icon never does two jobs.

pub use crate::common::eye::{HIDE_ICON, SHOW_ICON};
pub use crate::common::no_tick::CONFIRM_ICON;
pub use crate::common::ui::SAVE_ICON;

pub const ADD_ICON: &str = "list-add-symbolic";
pub const REMOVE_ICON: &str = "list-remove-symbolic";
pub const DELETE_ICON: &str = "edit-delete-symbolic";
pub const UNINSTALL_ICON: &str = "user-trash-symbolic";
pub const INSTALL_ICON: &str = "system-software-install-symbolic";
pub const UPDATE_ICON: &str = "software-update-available-symbolic";
pub const APPS_ICON: &str = "trindle-apps-symbolic";
pub const DISCOVER_ICON: &str = "trindle-discover-symbolic";
pub const RATING_ICON: &str = "starred-symbolic";
pub const DEFAULT_ICON: &str = "emblem-ok-symbolic";
pub const FAVOURITES_ICON: &str = "trindle-favourites-list-symbolic";

pub const CLOSE_ICON: &str = "window-close-symbolic";
pub const STOP_ICON: &str = "media-playback-stop-symbolic";
pub const FORCE_CLOSE_ICON: &str = "process-stop-symbolic";
pub const BACK_ICON: &str = "go-previous-symbolic";
pub const NEXT_ICON: &str = "go-next-symbolic";
pub const EARLIER_ICON: &str = "media-skip-backward-symbolic";
pub const LATER_ICON: &str = "media-skip-forward-symbolic";
pub const SKIP_ICON: &str = "media-seek-forward-symbolic";

pub const PIN_ICON: &str = "view-pin-symbolic";
pub const HOLD_ICON: &str = "media-playback-pause-symbolic";
pub const SNOOZE_ICON: &str = "alarm-symbolic";
pub const NOTIFICATIONS_ICON: &str = "preferences-system-notifications-symbolic";
pub const NOTE_ICON: &str = "mail-unread-symbolic";
pub const CUP_ICON: &str = "trindle-keep-awake-symbolic";

pub const COPY_ICON: &str = "edit-copy-symbolic";
pub const PASTE_ICON: &str = "edit-paste-symbolic";
pub const CLIPBOARD_ICON: &str = "trindle-clipboard-symbolic";
pub const KEEP_BOTH_ICON: &str = "trindle-keep-both-symbolic";

pub const OPEN_ICON: &str = "document-open-symbolic";
pub const OPEN_FOLDER_ICON: &str = "folder-open-symbolic";
pub const PREVIEW_ICON: &str = "trindle-preview-symbolic";
pub const SEARCH_ICON: &str = "edit-find-symbolic";
pub const MORE_ICON: &str = "view-more-symbolic";
pub const SETTINGS_ICON: &str = "preferences-system-symbolic";

pub const REFRESH_ICON: &str = "view-refresh-symbolic";
pub const RESTART_ICON: &str = "system-reboot-symbolic";
pub const UNDO_ICON: &str = "edit-undo-symbolic";
pub const RESTORE_ICON: &str = "document-revert-symbolic";
pub const EDIT_ICON: &str = "document-edit-symbolic";
pub const EXPORT_ICON: &str = "document-send-symbolic";
pub const MOVE_ICON: &str = "send-to-symbolic";
pub const SEND_ICON: &str = "mail-send-symbolic";

pub const POWER_ICON: &str = "system-shutdown-symbolic";
pub const DRIVE_OFF_ICON: &str = "trindle-drive-power-off-symbolic";
pub const CHECK_FAULTS_ICON: &str = "trindle-check-faults-symbolic";
pub const MOUNT_ICON: &str = "insert-link-symbolic";
pub const OPEN_APP_ICON: &str = "media-playback-start-symbolic";
pub const TEST_SOUND_ICON: &str = "sound-symbolic";
pub const BACKSPACE_ICON: &str = "edit-clear-symbolic";
pub const FRESH_START_ICON: &str = "edit-clear-all-symbolic";
pub const UNLOCK_ICON: &str = "changes-allow-symbolic";
pub const EYE_DROPPER_ICON: &str = "color-select-symbolic";

#[cfg(test)]
pub const ALL: [(&str, &str); 57] = [
    ("HIDE_ICON", HIDE_ICON), ("SHOW_ICON", SHOW_ICON), ("CONFIRM_ICON", CONFIRM_ICON), ("SAVE_ICON", SAVE_ICON),
    ("ADD_ICON", ADD_ICON), ("REMOVE_ICON", REMOVE_ICON), ("DELETE_ICON", DELETE_ICON), ("UNINSTALL_ICON", UNINSTALL_ICON),
    ("INSTALL_ICON", INSTALL_ICON), ("UPDATE_ICON", UPDATE_ICON), ("APPS_ICON", APPS_ICON), ("DISCOVER_ICON", DISCOVER_ICON),
    ("RATING_ICON", RATING_ICON), ("DEFAULT_ICON", DEFAULT_ICON), ("FAVOURITES_ICON", FAVOURITES_ICON),
    ("CLOSE_ICON", CLOSE_ICON), ("STOP_ICON", STOP_ICON), ("FORCE_CLOSE_ICON", FORCE_CLOSE_ICON), ("BACK_ICON", BACK_ICON),
    ("NEXT_ICON", NEXT_ICON), ("EARLIER_ICON", EARLIER_ICON), ("LATER_ICON", LATER_ICON), ("SKIP_ICON", SKIP_ICON), ("PIN_ICON", PIN_ICON),
    ("HOLD_ICON", HOLD_ICON), ("SNOOZE_ICON", SNOOZE_ICON), ("NOTIFICATIONS_ICON", NOTIFICATIONS_ICON), ("NOTE_ICON", NOTE_ICON),
    ("CUP_ICON", CUP_ICON), ("COPY_ICON", COPY_ICON), ("PASTE_ICON", PASTE_ICON), ("CLIPBOARD_ICON", CLIPBOARD_ICON),
    ("KEEP_BOTH_ICON", KEEP_BOTH_ICON), ("OPEN_ICON", OPEN_ICON), ("OPEN_FOLDER_ICON", OPEN_FOLDER_ICON),
    ("PREVIEW_ICON", PREVIEW_ICON), ("SEARCH_ICON", SEARCH_ICON), ("MORE_ICON", MORE_ICON), ("SETTINGS_ICON", SETTINGS_ICON),
    ("REFRESH_ICON", REFRESH_ICON), ("RESTART_ICON", RESTART_ICON), ("UNDO_ICON", UNDO_ICON), ("RESTORE_ICON", RESTORE_ICON),
    ("EDIT_ICON", EDIT_ICON), ("EXPORT_ICON", EXPORT_ICON), ("MOVE_ICON", MOVE_ICON), ("SEND_ICON", SEND_ICON),
    ("POWER_ICON", POWER_ICON), ("DRIVE_OFF_ICON", DRIVE_OFF_ICON), ("CHECK_FAULTS_ICON", CHECK_FAULTS_ICON),
    ("MOUNT_ICON", MOUNT_ICON), ("OPEN_APP_ICON", OPEN_APP_ICON), ("TEST_SOUND_ICON", TEST_SOUND_ICON), ("BACKSPACE_ICON", BACKSPACE_ICON),
    ("FRESH_START_ICON", FRESH_START_ICON), ("UNLOCK_ICON", UNLOCK_ICON), ("EYE_DROPPER_ICON", EYE_DROPPER_ICON),
];

#[cfg(test)]
#[path = "icons_tests.rs"]
mod icons_tests;
