//! `WindowKind::AnchoredPopup`: an override-redirect window positioned relative to its parent.
//!
//! The window manager leaves such a window alone, so a window moves its popups when it moves. The X
//! server never gives a popup the focus either: the focused window hands its popups what is typed.

use anyhow::Context as _;
use gpui::{
    Bounds, DevicePixels, Pixels, Point, Size, point,
    popup::{PopupOptions, clamp_popup_anchor_rect, place_popup},
    px, size,
};
use gpui_util::ResultExt;
use x11rb::{
    protocol::{
        randr::ConnectionExt as _,
        xproto::{self, ConnectionExt as _},
    },
    xcb_ffi::XCBConnection,
};

use super::window::{X11WindowStatePtr, get_reply};

pub(super) struct Popup {
    options: PopupOptions,
    /// Where the popup is, relative to its parent's origin.
    position: Point<Pixels>,
    /// The place on the screen last asked for, until the server reports it.
    requested: Option<Point<DevicePixels>>,
    /// Whether the application has moved the popup through the window's raw handle, which gpui then
    /// leaves in its place.
    moved: bool,
    /// Whether the popup gets the keyboard when it is pressed. A popup without a grab does so once
    /// the application has activated it.
    pub(super) takes_keyboard: bool,
}

impl Popup {
    /// Returns the popup and its bounds on the screen.
    pub(super) fn new(
        options: PopupOptions,
        parent: &X11WindowStatePtr,
        size: Size<Pixels>,
    ) -> anyhow::Result<(Self, Bounds<Pixels>)> {
        anyhow::ensure!(
            !options.grab || parent.takes_popup_grab(),
            "a grabbing popup can't be the child of a popup without a grab"
        );
        let mut popup = Self {
            takes_keyboard: options.grab,
            options,
            position: Point::default(),
            requested: None,
            moved: false,
        };
        let bounds = popup.place(parent, size)?;
        Ok((popup, bounds))
    }

    pub(super) fn grabs(&self) -> bool {
        self.options.grab
    }

    pub(super) fn position(&self) -> Point<Pixels> {
        self.position
    }

    /// Finds the bounds to ask for with a new size, or none if the popup, which is at `current`
    /// now, has them already.
    pub(super) fn resize(
        &mut self,
        parent: &X11WindowStatePtr,
        size: Size<Pixels>,
        current: Bounds<Pixels>,
        scale_factor: f32,
    ) -> anyhow::Result<Option<Bounds<DevicePixels>>> {
        let bounds = if self.moved {
            let origin = parent.state.borrow().bounds().origin + self.position;
            Bounds::new(origin, size.map(|length| length.max(px(1.))))
        } else {
            self.place(parent, size)?
        }
        .to_device_pixels(scale_factor);
        // The server reports no change if there is none.
        if self.requested.is_none() && bounds == current.to_device_pixels(scale_factor) {
            return Ok(None);
        }
        self.requested = Some(bounds.origin);
        Ok(Some(bounds))
    }

    fn place(
        &mut self,
        parent: &X11WindowStatePtr,
        size: Size<Pixels>,
    ) -> anyhow::Result<Bounds<Pixels>> {
        let (xcb, root, scale_factor, parent_size) = parent.placement();
        // The parent's own bounds can be behind what the window manager has done since.
        let reply = get_reply(
            || "X11 TranslateCoordinates for a popup's parent failed.",
            xcb.translate_coordinates(parent.x_window, root, 0, 0),
        )?;
        let origin = point(
            px(reply.dst_x as f32 / scale_factor),
            px(reply.dst_y as f32 / scale_factor),
        );
        let mut anchor_rect = clamp_popup_anchor_rect(self.options.anchor_rect, parent_size);
        anchor_rect.origin += origin;
        let bounds = place_popup(
            self.options.anchor,
            self.options.gravity,
            self.options.constraint_adjustment,
            anchor_rect,
            self.options.offset,
            size.map(|length| length.max(px(1.))),
            monitor_bounds(
                &xcb,
                root,
                to_device_pixels(anchor_rect.center(), scale_factor),
            )?
            .to_pixels(scale_factor),
        );
        self.position = bounds.origin - origin;
        Ok(bounds)
    }

    /// Finds the place to ask for once the parent has moved to `origin`, or none if the popup, which
    /// is at `current` now, is there already.
    pub(super) fn follow(
        &mut self,
        origin: Point<Pixels>,
        current: Point<Pixels>,
        scale_factor: f32,
    ) -> Option<Point<DevicePixels>> {
        let place = to_device_pixels(origin + self.position, scale_factor);
        if self.requested.is_none() && place == to_device_pixels(current, scale_factor) {
            return None;
        }
        self.requested = Some(place);
        Some(place)
    }

    /// The server has the popup at `origin` now, with its parent at `parent_origin`.
    pub(super) fn moved(
        &mut self,
        origin: Point<Pixels>,
        parent_origin: Point<Pixels>,
        scale_factor: f32,
    ) {
        let place = to_device_pixels(origin, scale_factor);
        match self.requested {
            Some(requested) if requested == place => self.requested = None,
            // The answer to an earlier request.
            Some(_) => {}
            None if to_device_pixels(parent_origin + self.position, scale_factor) == place => {}
            None => {
                self.position = origin - parent_origin;
                self.moved = true;
            }
        }
    }
}

/// The bounds of the monitor that shows `position`, or those of the whole screen if none does.
fn monitor_bounds(
    xcb: &XCBConnection,
    root: xproto::Window,
    position: Point<DevicePixels>,
) -> anyhow::Result<Bounds<DevicePixels>> {
    // Servers without RandR 1.5 don't list monitors.
    let monitor = xcb
        .randr_get_monitors(root, true)
        .context("X11 GetMonitors failed.")
        .and_then(|cookie| Ok(cookie.reply()?))
        .log_err()
        .and_then(|reply| {
            reply
                .monitors
                .iter()
                .map(|monitor| device_bounds(monitor.x, monitor.y, monitor.width, monitor.height))
                .find(|bounds| bounds.contains(&position))
        });
    if let Some(monitor) = monitor {
        return Ok(monitor);
    }
    let screen = get_reply(
        || "X11 GetGeometry for the screen failed.",
        xcb.get_geometry(root),
    )?;
    Ok(device_bounds(0, 0, screen.width, screen.height))
}

fn to_device_pixels(position: Point<Pixels>, scale_factor: f32) -> Point<DevicePixels> {
    Bounds::new(position, Size::default())
        .to_device_pixels(scale_factor)
        .origin
}

fn device_bounds(x: i16, y: i16, width: u16, height: u16) -> Bounds<DevicePixels> {
    Bounds::new(
        point(DevicePixels(x.into()), DevicePixels(y.into())),
        size(DevicePixels(width.into()), DevicePixels(height.into())),
    )
}
