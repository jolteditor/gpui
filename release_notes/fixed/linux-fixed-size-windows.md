gpui_platform_linux: `WindowOptions::is_resizable` now works on Wayland and X11.
A window that isn't resizable keeps its size, and tiling window managers leave
it floating.
