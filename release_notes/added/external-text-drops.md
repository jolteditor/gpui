gpui: Text dragged in from another application can be dropped on elements: take
it with `on_drop::<ExternalText>`. Platforms report it with the new
`FileDropEvent::TextEntered`, on macOS, Windows, Wayland and X11. A drag that
has files as well, such as one from a file manager, is still an `ExternalPaths`.
