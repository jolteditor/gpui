gpui_platform_linux: `WindowKind::AnchoredPopup` now opens native popups on X11.
Popups with a grab get the keyboard of their parent window and are dismissed
once it loses the focus. `Window::activate_window` also gives the keyboard to a
popup without a grab.
