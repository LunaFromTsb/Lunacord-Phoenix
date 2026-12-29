# Settings tab labels (the reference mod settings)
setting-delete-style = Deleted messages (restart)
setting-delete-style-option-off = Off
setting-delete-style-option-overlay = Red background
setting-delete-style-option-text = Red text
setting-collapse-deleted = Collapse deleted messages (restart)
setting-edit-history = Edit history (restart)
setting-edit-history-option-off = Off
setting-edit-history-option-link = Behind a "History" link
setting-edit-history-option-below = Below the message
setting-edit-history-option-above = Above the message (Vencord)
setting-keep-attachments = Keep removed attachments
setting-ignore-bots = Ignore bots
setting-ignore-self = Ignore my messages
setting-ignore-users = Ignored users (ids)
setting-ignore-channels = Ignored channels (ids)
setting-ignore-guilds = Ignored servers (ids)
setting-keep-across-restarts = Keep history across restarts
setting-days-to-keep = Days to keep history (0: no limit)
setting-cache-size = Messages remembered before an edit or deletion
setting-write-log = Write messages.jsonl

# Message menu
menu-remove-deleted = Remove Deleted Message
menu-clear-logs = Clear Message Logs
menu-clear-deleted = Clear Deleted Messages

# "Clear Message Logs" confirmation
confirm-title = Clear Message Logs?
confirm-body = Forgets every deleted message and edit history Message Logger kept, saved ones included
confirm-clear = Clear
confirm-cancel = Cancel
cleared = Message logs cleared.
none-to-clear = No deleted messages of this user to clear.

# Lines under a message, written into its text where the row cannot draw them
note-deleted = Deleted · { $time }
note-edited = edited { $time }
note-removed = Removed { $files } · { $time }
note-empty = (empty)

# Permanent local archive removal
purge-menu-title = Message actions
purge-message-id = Message ID: { $id }
purge-title = Permanently delete local copy?
purge-body = Removes this saved message, its edit history and cached images from this computer. Discord and separately exported copies are unchanged.
purge-code = Type { $code } to confirm. This is a local confirmation code, not Discord 2FA.
purge-field = Confirmation code
purge-confirm = Permanently delete local copy
purge-wrong = The code did not match.
purge-expired = The confirmation expired or the account changed. Open the message actions again.
purge-failed = Local deletion could not be completed: { $why }
purge-complete = The local saved message and media were permanently removed.
purge-unavailable = Local deletion is unavailable: { $why }
