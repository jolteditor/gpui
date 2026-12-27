use crate::{
    desktop::window_options,
    test,
    transition::{change_bounds, open_window, open_with_options},
};
use gpui::{
    AsyncApp, Bounds, Point, Window, WindowKind, WindowOptions, point,
    popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions},
    px, size,
};
use libtest_mimic::Completion;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::protocol::xproto::{ConfigureWindowAux, ConnectionExt as _};

#[test]
async fn popup_keeps_requested_origin_after_resize(cx: &mut AsyncApp) -> Completion {
    if cx.update(|cx| cx.compositor_name()) != "X11" {
        return Completion::ignored_with("requires X11 override-redirect windows");
    }

    let options = WindowOptions {
        kind: WindowKind::PopUp,
        ..window_options()
    };
    let requested = options.window_bounds.unwrap().get_bounds();
    let handle = open_with_options(options, cx).await;
    let resized = size(px(480.), px(320.));
    let (actual, scale) = change_bounds(
        handle,
        |window| window.resize(resized),
        move |window| {
            let scale = window.scale_factor();
            let actual = window.window_bounds().get_bounds().to_device_pixels(scale);
            (actual.size == resized.to_device_pixels(scale)).then_some((actual, scale))
        },
        cx,
    )
    .await;
    assert_eq!(actual.origin, requested.to_device_pixels(scale).origin);
    Completion::Completed
}

#[test]
async fn popup_that_the_application_moved_keeps_its_place(cx: &mut AsyncApp) -> Completion {
    if cx.update(|cx| cx.compositor_name()) != "X11" {
        return Completion::ignored_with("requires X11 override-redirect windows");
    }

    let parent = open_window(cx).await;
    let options = WindowOptions {
        kind: WindowKind::AnchoredPopup(PopupOptions {
            parent: parent.into(),
            anchor_rect: Bounds::new(point(px(20.), px(30.)), size(px(1.), px(1.))),
            anchor: PopupAnchor::TopLeft,
            gravity: PopupGravity::BottomRight,
            constraint_adjustment: PopupConstraintAdjustment::empty(),
            offset: Point::default(),
            grab: false,
        }),
        ..window_options()
    };
    let popup = open_with_options(options, cx).await;
    let raw_window = popup
        .update(cx, |_, window, _| {
            match HasWindowHandle::window_handle(window).unwrap().as_raw() {
                RawWindowHandle::Xcb(handle) => handle.window.get(),
                handle => panic!("unexpected window handle {handle:?}"),
            }
        })
        .unwrap();

    let place = (71, 83);
    let origin = move |window: &Window| {
        let bounds = window.bounds().to_device_pixels(window.scale_factor());
        (bounds.origin.x.0, bounds.origin.y.0)
    };
    change_bounds(
        popup,
        |_| {
            let (connection, _) = x11rb::connect(None).unwrap();
            let position = ConfigureWindowAux::new().x(place.0).y(place.1);
            connection
                .configure_window(raw_window, &position)
                .unwrap()
                .check()
                .unwrap();
        },
        move |window| (origin(window) == place).then_some(()),
        cx,
    )
    .await;

    let resized = size(px(300.), px(200.));
    let kept = change_bounds(
        popup,
        |window| window.resize(resized),
        move |window| (window.bounds().size == resized).then(|| origin(window)),
        cx,
    )
    .await;
    assert_eq!(kept, place);
    Completion::Completed
}
