gpui_platform_linux: On Wayland, a size given to `Window::resize` while the
window opens is no longer lost when the compositor's first configure arrives
before it is applied.
