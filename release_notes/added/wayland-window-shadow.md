gpui: Add `Window::set_client_shadow`, which gives a window or popup with
client-side decorations a shadow on Wayland. The shadow is outside of the
window, so it needs no client inset and takes no clicks.
