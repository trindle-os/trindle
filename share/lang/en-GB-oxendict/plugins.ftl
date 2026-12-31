# en-GB-oxendict: only the messages whose words differ from the house English (en-GB).
# Everything else falls back to English.

# Red words when a field's Kind is none of those there are. { $group } is the part; { $kind } is what it gave, in quotation marks.
plugins-field-kind = [{ $group }] Kind is { $kind }, but it must be switch, text, choice, note, button, or list.
