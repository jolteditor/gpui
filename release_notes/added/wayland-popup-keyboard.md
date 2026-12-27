gpui_platform_linux: `Window::activate_window` gives a Wayland popup without a
grab the keyboard and input method of its parent window until the popup closes
or its parent is pressed. Such popups could only get the keyboard with a grab,
which needs a press and closes the popup when the user goes to another window.
