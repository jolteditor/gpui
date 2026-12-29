# GPUI for Jolt

This is [GPUI](https://github.com/zed-industries/gpui) with changes that the code editor [Jolt](https://github.com/jolteditor/jolt) needs. The default branch, `jolt`, is GPUI's `main` as of [dae5f999](https://github.com/zed-industries/gpui/commit/dae5f999) (26 December 2026) with these merged in:

| Change | From |
|---|---|
| Windows: a click on a popup that was opened without the focus leaves the focus where it is | Branch [`windows-popup-focus`](https://github.com/jolteditor/gpui/tree/windows-popup-focus) |
| Wayland: `Window::set_client_shadow` gives a window or popup a shadow | Branch [`wayland-window-shadow`](https://github.com/jolteditor/gpui/tree/wayland-window-shadow) |
| Linux: `Window::set_corner_clip` rounds a window's corners | Branch [`linux-corner-clip`](https://github.com/jolteditor/gpui/tree/linux-corner-clip) |
| X11: `WindowKind::AnchoredPopup` | Branch [`x11-anchored-popups`](https://github.com/jolteditor/gpui/tree/x11-anchored-popups), on top of pull request 1019 |
| Wayland: a popup without a grab can have the keyboard, with `Window::activate_window` | Branch [`wayland-popup-keyboard`](https://github.com/jolteditor/gpui/tree/wayland-popup-keyboard), on top of `x11-anchored-popups` |
| Linux: `read_clipboard_async` doesn't wait on the main thread for a program that is slow to answer | Branch [`linux-clipboard-async`](https://github.com/jolteditor/gpui/tree/linux-clipboard-async) |
| Windows: `read_clipboard_async` doesn't wait on the main thread for a program that is slow to answer | Branch [`windows-clipboard-async`](https://github.com/jolteditor/gpui/tree/windows-clipboard-async) |
| Wayland: a window that the pointer isn't over no longer takes its place in another window for its own | Branch [`wayland-mouse-position`](https://github.com/jolteditor/gpui/tree/wayland-mouse-position) |
| Linux: a window that isn't resizable keeps its size, and tiling window managers leave it floating | Branch [`linux-fixed-size-windows`](https://github.com/jolteditor/gpui/tree/linux-fixed-size-windows) |
| Wayland: a size asked for with `Window::resize` while the window opens isn't lost | Branch [`wayland-resize-at-opening`](https://github.com/jolteditor/gpui/tree/wayland-resize-at-opening) |
| `TextSystem::advance` keeps the advances it has looked up, which made measuring text slow on Linux | Branch [`cache-glyph-advances`](https://github.com/jolteditor/gpui/tree/cache-glyph-advances) |
| `TextSystem::generic_font_family`: the family that the platform uses for a generic one, such as sans-serif | Branch [`generic-font-family`](https://github.com/jolteditor/gpui/tree/generic-font-family) |
| `PathPromptOptions::directory`: the folder that the system's open dialog starts in | Branch [`open-dialog-folder`](https://github.com/jolteditor/gpui/tree/open-dialog-folder) |
| Text can be dragged from other applications and dropped, and dragged to them (not on X11) | Branch [`external-text-drags`](https://github.com/jolteditor/gpui/tree/external-text-drags) |
| `App::set_hover_filter` says where elements can be hovered, so that everything rests while a menu is open | Branch [`hover-filter`](https://github.com/jolteditor/gpui/tree/hover-filter) |
| Wayland: closing a popup closes the popups opened from it first, where the desktop ended the app before | GPUI's pull request [871](https://github.com/zed-industries/gpui/pull/871) by Agustin Bustos Cazaux, still open |
| macOS and Windows: `WindowKind::AnchoredPopup` | GPUI's pull request [1019](https://github.com/zed-industries/gpui/pull/1019) by 황인성, still open |

Each change of our own has a branch on top of GPUI's `main` or of the change it needs. The tags `jolt-YYYY-MM-DD` are the states that versions of Jolt are built from. [Jolt's documentation](https://github.com/jolteditor/jolt/blob/master/docs/architecture.md#our-gpui) says how this is kept up to date. For anything but Jolt, use GPUI itself, whose own README follows.

---

# GPUI

[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](https://github.com/zed-industries/gpui/blob/main/LICENSE-APACHE)
[![Crates.io](https://img.shields.io/crates/v/gpui.svg)](https://crates.io/crates/gpui)
[![Downloads](https://img.shields.io/crates/d/gpui.svg)](https://crates.io/crates/gpui)
[![Docs](https://docs.rs/gpui/badge.svg)](https://docs.rs/gpui)
[![Discord](https://img.shields.io/badge/discord-%23gpui-7389D8.svg?logo=discord&logoColor=ffffff)](https://discord.com/invite/zedindustries)

## What is GPUI?

GPUI is a GPU-accelerated UI framework for Rust from the creators of [Zed](https://zed.dev) and [Delta](https://delta.dev). It runs natively on macOS, Windows, Linux, and FreeBSD, and in the browser via WebAssembly. iOS support is experimental. GPUI is free and open source under Apache-2.0.

## Pre-1.0 Status

GPUI is pre-1.0 and evolves actively alongside Zed and Delta, so releases can include breaking API changes.

**Rust version:** GPUI makes no guarantees about a minimum supported Rust version (MSRV) and tracks the latest stable release (`rustup update stable`). [Multithreaded web builds](https://gpui.rs/docs/platforms/web/), the default on web, require nightly Rust.

## Design Goals

* **Fast:** Draws directly on each platform's graphics API (`Metal`, `DirectX 11`, `wgpu`, WebAssembly) at 120fps.
* **Familiar layout & styling:** Flexbox layout alongside spacing, colors, borders, and hover states written as Rust method calls that read like Tailwind classes.
* **Declarative views, explicit state:** Views build element trees from state like React, without a Virtual DOM or hooks: update a plain Rust struct, call `cx.notify()`, and GPUI draws the next frame.
* **Proven in production:** Powers [Zed](https://zed.dev) and [Delta](https://delta.dev) every millisecond across desktop and the web.

## Start a desktop app

Install the [system dependencies](https://gpui.rs/docs/installation/#system-dependencies) for your OS, then run:

```sh
cargo new my-app
cd my-app
cargo add gpui gpui_platform --features gpui_platform/font-kit,gpui_platform/wayland,gpui_platform/x11
```

`gpui` provides the UI types. [`gpui_platform`](https://crates.io/crates/gpui_platform) connects them to your OS. Upgrade both crates together.

To open a window, replace `src/main.rs` with the [quick start example](https://gpui.rs/docs/#write-main) and run `cargo run`.

## Docs

* **[Get Started Guide](https://gpui.rs/get-started):** Set up your platform toolchain and open your first interactive window.
* **[Documentation](https://gpui.rs/docs/):** Guides on entities, contexts, views and elements, actions, async, accessibility, and testing.
* **[GPUI Rust API Docs (`docs.rs`)](https://docs.rs/gpui):** Searchable reference for every GPUI type, trait, and styling method.
* **[Official Examples](https://github.com/zed-industries/gpui/tree/main/crates/gpui/examples):** Runnable examples covering layout, text input, virtualized lists, custom shaders, menus, and AccessKit (`cargo run -p gpui --example hello_world`).

## Optional Dependency Patches

Some of GPUI's transitive dependencies have bugs that are fixed in forks but not in any release GPUI can use yet. GPUI doesn't apply these fixes itself, because Cargo ignores `[patch]` sections from dependencies. If you need a fix, add the matching entry to your application's root `Cargo.toml`:

```toml
[patch.crates-io]
# Linux: limits idle callbacks to about 10 ms per event-loop dispatch, so a flood
# of them can't starve input and display events. Not in any calloop release.
calloop = { git = "https://github.com/zed-industries/calloop", rev = "3759371fee14c40066d64777e2a36b6ffcc22590" }

# Linux and other EGL users: returns an error instead of panicking when an EGL call
# fails but eglGetError reports EGL_SUCCESS, which some drivers do. Not upstream.
khronos-egl = { git = "https://github.com/zed-industries/khronos-egl", rev = "42214b36347b108fd9630ca6254b96dde59e04fe" }

# Windows with the `screen-capture` feature, GPUI 0.3.0 and earlier only: fixes
# monitor names in the screen capture source list. Upstream fixed this in
# windows-capture 2.x (NiiightmareXD/windows-capture#148), but scap still depends
# on 1.x. Later GPUI versions don't include screen capture.
windows-capture = { git = "https://github.com/zed-industries/windows-capture.git", rev = "f0d6c1b6691db75461b732f6d5ff56eed002eeb9" }

# Web with the `multithreaded` feature, GPUI 0.3.0 and earlier only: silences
# wasm-bindgen's "using deprecated parameters for the initialization function"
# warning that each worker thread logs at startup. Threads work the same without
# it. Later GPUI versions depend on the fork directly.
wasm_thread = { git = "https://github.com/zed-industries/wasm_thread", rev = "0cf96c7708dfb97ccf3da50347e25edcf75d6937" }
```

## Community

Before contributing or participating in community spaces, please read the **[Zed Code of Conduct](https://zed.dev/code-of-conduct)**.

* **[Discord (`#gpui`)](https://discord.com/invite/zedindustries):** Chat with other builders and the Zed team, ask questions, and share screenshots.
* **[GitHub Discussions](https://github.com/zed-industries/gpui/discussions):** Suggest ideas, ask architectural questions, and share projects.
* **[Showcase & Ecosystem (`gpui.rs`)](https://gpui.rs/community):** Explore apps, libraries, and tools built with or for GPUI in [Awesome GPUI](https://zed-industries.github.io/awesome-gpui/) or [add your own project](https://github.com/zed-industries/awesome-gpui/blob/main/CONTRIBUTING.md).

### Contributing

If you'd like to help improve GPUI, read the **[Contributing Guide](https://github.com/zed-industries/gpui/blob/main/CONTRIBUTING.md)**:

* For bug fixes, docs, and examples, [open an issue](https://github.com/zed-industries/gpui/issues) and link your pull request to it.
* For new core features or architectural changes, start a [GitHub Discussion](https://github.com/zed-industries/gpui/discussions) first to align with maintainers.

## Thanks

GPUI is the work of the team at Zed alongside everyone in the community who has contributed code, platform fixes, bug reports, docs, and ecosystem crates.

## License

GPUI is free, open source, and licensed under **[Apache-2.0](https://github.com/zed-industries/gpui/blob/main/LICENSE-APACHE)**.

Bundled fonts have their own licenses in [assets/fonts](https://github.com/zed-industries/gpui/tree/main/assets/fonts). The [SVG example artwork](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/svg/dragon.svg) is from [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Dragon_clip_art.svg) and is licensed under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). The color-channel fixture is adapted from [Lucide Grip](https://lucide.dev/icons/grip); see its [license notice](https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/image/color.svg.LICENSE).
