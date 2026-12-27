gpui_platform_linux: `read_clipboard_async` no longer blocks the main thread
while the program that owns the clipboard is slow to answer. On X11, reading
gives up after four seconds in all instead of eight.
