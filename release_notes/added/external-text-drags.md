gpui: Text can be dragged to other applications, on macOS, Windows and Wayland.
`ExternalDragPayload::Text` is the payload for it, with a `TextDrag` that has
the text and, for macOS, a picture. `Window::start_external_drag` hands a drag
to the platform that the application tracks itself rather than with `on_drag`.
Drops from the platform now have the modifiers that are held.
