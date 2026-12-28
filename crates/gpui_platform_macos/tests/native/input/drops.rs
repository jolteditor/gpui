//! Text and files that other applications drag into a window.
use super::input_window;
use crate::{macos::native_view, test};
use gpui::{AsyncApp, ExternalPaths, ExternalText, Window, div, prelude::*};
use objc2::{
    AnyThread, DefinedClass, class, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, Bool},
};
use objc2_app_kit::{NSDragOperation, NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::{NSArray, NSObject, NSPoint, NSString};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

#[derive(Debug, PartialEq)]
enum Dropped {
    Text(String),
    Files(Vec<PathBuf>),
}

struct DropTarget(Rc<RefCell<Vec<Dropped>>>);

impl Render for DropTarget {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (texts, files) = (self.0.clone(), self.0.clone());
        div()
            .id("target")
            .size_full()
            .on_drop(move |text: &ExternalText, _, _| {
                texts.borrow_mut().push(Dropped::Text(text.0.clone()));
            })
            .on_drop(move |paths: &ExternalPaths, _, _| {
                let paths = paths.paths().to_vec();
                files.borrow_mut().push(Dropped::Files(paths));
            })
    }
}

define_class!(
    /// What AppKit tells a window about a drag from another application (`NSDraggingInfo`), as far
    /// as GPUI asks for it.
    // SAFETY: `NSObject` has no requirements for subclasses, and this one doesn't implement `Drop`.
    #[unsafe(super(NSObject))]
    #[ivars = Retained<NSPasteboard>]
    struct DraggingInfo;

    impl DraggingInfo {
        #[unsafe(method(draggingLocation))]
        fn location(&self) -> NSPoint {
            NSPoint::new(10., 10.)
        }

        #[unsafe(method(draggingSource))]
        fn source(&self) -> *mut AnyObject {
            std::ptr::null_mut()
        }

        #[unsafe(method_id(draggingPasteboard))]
        fn pasteboard(&self) -> Retained<NSPasteboard> {
            self.ivars().clone()
        }
    }
);

impl DraggingInfo {
    fn new(pasteboard: Retained<NSPasteboard>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(pasteboard);
        // SAFETY: `NSObject`'s initializer takes no arguments.
        unsafe { msg_send![super(this), init] }
    }
}

/// A pasteboard of the drag's own, with `write` having filled it.
fn drag(write: impl FnOnce(&NSPasteboard)) -> Retained<DraggingInfo> {
    // SAFETY: This class method returns an autoreleased pasteboard with a name of its own.
    let pasteboard: Retained<NSPasteboard> =
        unsafe { msg_send![class!(NSPasteboard), pasteboardWithUniqueName] };
    pasteboard.clearContents();
    write(&pasteboard);
    DraggingInfo::new(pasteboard)
}

#[test]
async fn text_and_files_are_dropped(cx: &mut AsyncApp) {
    let dropped = Rc::new(RefCell::new(Vec::new()));
    let handle = input_window(cx, {
        let dropped = dropped.clone();
        move |_| DropTarget(dropped)
    })
    .await;
    let window = handle
        .update(cx, |_, window, _| native_view(window).window())
        .unwrap()
        .expect("view is attached to its window");

    let text = drag(|pasteboard| {
        // SAFETY: AppKit defines the type for as long as the process runs.
        let kind = unsafe { NSPasteboardTypeString };
        pasteboard.setString_forType(&NSString::from_str("naïve"), kind);
    });
    // Finder offers the names as text too.
    let files = drag(|pasteboard| {
        // SAFETY: As above. The property list for this type is an array of paths.
        unsafe {
            #[expect(deprecated, reason = "The type that windows register for files")]
            let kind = objc2_app_kit::NSFilenamesPboardType;
            let paths = NSArray::from_slice(&[&*NSString::from_str("/tmp/a file")]);
            let _: Bool = msg_send![pasteboard, setPropertyList: &*paths, forType: kind];
            pasteboard.setString_forType(&NSString::from_str("a file"), NSPasteboardTypeString);
        }
    });
    let nothing = drag(|_| {});

    // SAFETY: GPUI's window class implements these methods of `NSDraggingDestination`, which use of
    // their argument only what `DraggingInfo` has.
    unsafe {
        for info in [&text, &files] {
            let operation: NSDragOperation = msg_send![&*window, draggingEntered: &**info];
            assert_eq!(operation, NSDragOperation::Copy);
            let operation: NSDragOperation = msg_send![&*window, draggingUpdated: &**info];
            assert_eq!(operation, NSDragOperation::Copy);
            let performed: Bool = msg_send![&*window, performDragOperation: &**info];
            assert!(performed.as_bool());
            let _: () = msg_send![&*window, concludeDragOperation: &**info];
        }
        let operation: NSDragOperation = msg_send![&*window, draggingEntered: &*nothing];
        assert_eq!(operation, NSDragOperation::None);
    }
    assert_eq!(
        *dropped.borrow(),
        [
            Dropped::Text("naïve".to_string()),
            Dropped::Files(vec![PathBuf::from("/tmp/a file")]),
        ]
    );
}
