//! Theme contrast of the handset's status icons. Do not override the UIKit
//! interface style: the WKWebView media query must continue reflecting the OS
//! rather than the app's explicitly selected palette.
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{ffi, msg_send, sel};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use tauri::{AppHandle, Listener, Manager};

static DARK_BACKGROUND: AtomicBool = AtomicBool::new(false);
static INSTALLED: OnceLock<bool> = OnceLock::new();

// UIStatusBarStyle: lightContent = 1, darkContent = 3 (iOS 13+; min iOS 15).
unsafe extern "C-unwind" fn preferred_style(_: *mut AnyObject, _: Sel) -> isize {
    if DARK_BACKGROUND.load(Ordering::Relaxed) {
        1
    } else {
        3
    }
}

pub(crate) fn listen(app: &AppHandle) {
    let handle = app.clone();
    app.listen_any("ios:dark-background", move |event| {
        let dark = match event.payload().trim() {
            "true" => true,
            "false" => false,
            _ => return,
        };
        if let Some(window) = handle.get_webview_window("main") {
            let _ = window.with_webview(move |webview| {
                // SAFETY: live main webview controller, invoked on UIKit thread.
                unsafe { apply(webview.view_controller().cast(), dark) };
            });
        }
    });
}

unsafe fn apply(controller: *mut AnyObject, dark: bool) {
    if controller.is_null() {
        return;
    }
    let Some(tao) = AnyClass::get(c"TaoUIViewController") else {
        return;
    };
    if ffi::object_getClass(controller) != std::ptr::from_ref(tao) {
        return;
    }
    DARK_BACKGROUND.store(dark, Ordering::Relaxed);
    // Locked tao 0.37.2 inherits preferredStatusBarStyle. Install only on the
    // app's actual root controller class, never UIViewController itself. If a
    // later tao owns the method, preserve its implementation.
    let installed = INSTALLED.get_or_init(|| {
        let imp: Imp = std::mem::transmute::<
            unsafe extern "C-unwind" fn(*mut AnyObject, Sel) -> isize,
            Imp,
        >(preferred_style);
        ffi::class_addMethod(
            std::ptr::from_ref(tao).cast_mut(),
            sel!(preferredStatusBarStyle),
            imp,
            c"q@:".as_ptr(),
        )
        .as_bool()
    });
    if *installed {
        let () = msg_send![controller, setNeedsStatusBarAppearanceUpdate];
    }
}
