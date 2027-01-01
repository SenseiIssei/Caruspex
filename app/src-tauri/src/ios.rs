// iOS: what the page cannot do itself. Over UIKit the screen stays on while
// something is measured, and the symbols in the status bar follow the light or
// dark look of the app. And where the app was installed from.
use std::sync::OnceLock;

use objc2::MainThreadMarker;
use objc2_foundation::NSBundle;
use objc2_ui_kit::{UIApplication, UIUserInterfaceStyle};
use tauri::AppHandle;

static APP: OnceLock<AppHandle> = OnceLock::new();

/// Called once at the start; without it the calls below do nothing.
pub(crate) fn set_app(app: AppHandle) {
    let _ = APP.set(app);
}

/// Installed by TestFlight, not by the App Store: Apple names the receipt of
/// a test version differently, and only that tells the two apart.
pub(crate) fn from_testflight() -> bool {
    NSBundle::mainBundle()
        .appStoreReceiptURL()
        .and_then(|receipt| receipt.lastPathComponent())
        .is_some_and(|name| name.to_string() == "sandboxReceipt")
}

/// The app of this project and not one somebody builds from it under a name of
/// their own, which gets its versions elsewhere.
pub(crate) fn is_ours() -> bool {
    NSBundle::mainBundle()
        .bundleIdentifier()
        .is_some_and(|id| id.to_string() == "dev.senseiissei.caruspex")
}

// UIKit is for the main thread only. The caller does not wait.
fn on_main(change: impl FnOnce(&UIApplication) + Send + 'static) {
    if let Some(app) = APP.get() {
        let _ = app.run_on_main_thread(move || {
            if let Some(main) = MainThreadMarker::new() {
                change(&UIApplication::sharedApplication(main));
            }
        });
    }
}

/// While values are read the phone does not switch its screen off.
pub(crate) fn keep_screen_on(on: bool) {
    on_main(move |app| app.setIdleTimerDisabled(on));
}

/// "light", "dark", or like the system.
pub(crate) fn set_appearance(appearance: &str) {
    let style = match appearance {
        "light" => UIUserInterfaceStyle::Light,
        "dark" => UIUserInterfaceStyle::Dark,
        _ => UIUserInterfaceStyle::Unspecified,
    };
    on_main(move |app| {
        // The app has one window and one scene, so the old list is enough.
        #[allow(deprecated)]
        for window in app.windows() {
            window.setOverrideUserInterfaceStyle(style);
        }
    });
}
