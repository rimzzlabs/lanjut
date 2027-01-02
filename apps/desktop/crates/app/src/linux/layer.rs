//! A thin layer around the Linux platform of GPUI, for the size of the
//! interface. GPUI has no call that changes the scale of a window. So the
//! window of GPUI keeps the points of the desktop, and the app gets larger or
//! smaller ones of its own. Each place and each size changes its points here,
//! on its way in and out. The pixels stay the same, so the letters stay sharp.
//!
//! At 100 percent every value goes through as it is.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use futures_channel::oneshot;
use gpui::{
    Action, ActivationPolicy, ActivityGuard, AnyWindowHandle, AppLifecyclePhase, Application,
    BackgroundExecutor, ClipboardItem, ClipboardReadError, CursorStyle, ForegroundExecutor,
    GraphicalEnvironment, Keymap, Menu, MenuItem, OwnedMenu, PathPromptOptions, Platform,
    PlatformDisplay, PlatformGestures, PlatformInfo, PlatformKeyboardLayout,
    PlatformKeyboardMapper, PlatformTextSystem, PlatformWindow, PowerMode, Result,
    ScreenCaptureSource, SystemNotification, SystemNotificationResponse, Task, ThermalState,
    WindowAppearance, WindowButtonLayout, WindowParams, WindowingRequest,
};
use serde_json::Value;

mod input;
#[cfg(test)]
mod lists;
mod points;
mod window;

pub use input::{Placed, last_word};
use points::Points;
use window::Layer;

/// Writes methods that only ask the part of GPUI below. Each method of the two
/// traits is in this layer, also one that has a body in the trait: without a
/// line here, GPUI would get that body and not its own answer. A test compares
/// the lists.
macro_rules! pass {
    ($(fn $name:ident(&$this:ident $(, $part:ident: $kind:ty)*) $(-> $gives:ty)?;)*) => {$(
        fn $name(&$this $(, $part: $kind)*) $(-> $gives)? {
            $this.0.$name($($part),*)
        }
    )*};
}
use pass;

/// The app on the platform of GPUI, with the layer between them.
pub fn application() -> Application {
    Application::with_platform(Rc::new(Desktop(gpui_platform::current_platform(false))))
}

/// A screen of `displays` has the points of the desktop, and not those of the
/// app. It is the same screen at each size of the interface.
struct Desktop(Rc<dyn Platform>);

impl Platform for Desktop {
    fn open_window(
        &self,
        handle: AnyWindowHandle,
        mut options: WindowParams,
    ) -> Result<Box<dyn PlatformWindow>> {
        let points = Points::now();
        options.bounds = points.bounds_out(options.bounds);
        options.window_min_size = options.window_min_size.map(|size| points.size_out(size));
        Ok(Box::new(Layer(self.0.open_window(handle, options)?)))
    }

    pass! {
        fn platform_info(&self) -> PlatformInfo;
        fn background_executor(&self) -> BackgroundExecutor;
        fn foreground_executor(&self) -> ForegroundExecutor;
        fn text_system(&self) -> Arc<dyn PlatformTextSystem>;
        fn run(&self, on_finish_launching: Box<dyn FnOnce()>);
        fn quit(&self);
        fn set_initial_windowing(&self, request: WindowingRequest);
        fn request_windowing(&self, request: WindowingRequest) -> Task<Result<()>>;
        fn restart(&self, binary_path: Option<PathBuf>, arguments: Vec<OsString>);
        fn activate(&self, ignoring_other_apps: bool);
        fn set_activation_policy(&self, policy: ActivationPolicy);
        fn hide(&self);
        fn hide_other_apps(&self);
        fn unhide_other_apps(&self);
        fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>>;
        fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>>;
        fn on_displays_changed(&self, callback: Box<dyn FnMut()>);
        fn active_window(&self) -> Option<AnyWindowHandle>;
        fn window_stack(&self) -> Option<Vec<AnyWindowHandle>>;
        fn is_screen_capture_supported(&self) -> bool;
        fn screen_capture_sources(&self) -> oneshot::Receiver<Result<Vec<Rc<dyn ScreenCaptureSource>>>>;
        fn window_appearance(&self) -> WindowAppearance;
        fn set_window_appearance(&self, appearance: Option<WindowAppearance>);
        fn button_layout(&self) -> Option<WindowButtonLayout>;
        fn text_scale_factor(&self) -> f32;
        fn on_text_scale_factor_change(&self, callback: Box<dyn FnMut()>);
        fn open_url(&self, url: &str);
        fn on_open_urls(&self, callback: Box<dyn FnMut(Vec<String>)>);
        fn register_url_scheme(&self, url: &str) -> Task<Result<()>>;
        fn prompt_for_paths(&self, options: PathPromptOptions) -> oneshot::Receiver<Result<Option<Vec<PathBuf>>>>;
        fn prompt_for_new_path(&self, directory: &Path, suggested_name: Option<&str>) -> oneshot::Receiver<Result<Option<PathBuf>>>;
        fn can_select_mixed_files_and_dirs(&self) -> bool;
        fn reveal_path(&self, path: &Path);
        fn open_with_system(&self, path: &Path);
        fn on_quit(&self, callback: Box<dyn FnMut() -> bool>);
        fn on_reopen(&self, callback: Box<dyn FnMut()>);
        fn on_system_sleep(&self, callback: Box<dyn FnMut()>);
        fn on_system_wake(&self, callback: Box<dyn FnMut()>);
        fn on_app_lifecycle(&self, callback: Box<dyn FnMut(AppLifecyclePhase)>);
        fn on_memory_warning(&self, callback: Box<dyn FnMut()>);
        fn gestures(&self) -> Option<Rc<dyn PlatformGestures>>;
        fn set_menus(&self, menus: Vec<Menu>, keymap: &Keymap);
        fn get_menus(&self) -> Option<Vec<OwnedMenu>>;
        fn set_dock_menu(&self, menu: Vec<MenuItem>, keymap: &Keymap);
        fn perform_dock_menu_action(&self, action: usize);
        fn add_recent_document(&self, path: &Path);
        fn on_app_menu_action(&self, callback: Box<dyn FnMut(&dyn Action)>);
        fn on_will_open_app_menu(&self, callback: Box<dyn FnMut()>);
        fn on_validate_app_menu_command(&self, callback: Box<dyn FnMut(&dyn Action) -> bool>);
        fn debug_state(&self) -> Value;
        fn thermal_state(&self) -> ThermalState;
        fn on_thermal_state_change(&self, callback: Box<dyn FnMut()>);
        fn prevent_idle_sleep(&self, reason: &str) -> Task<Result<ActivityGuard>>;
        fn power_mode(&self) -> PowerMode;
        fn on_power_mode_change(&self, callback: Box<dyn FnMut()>);
        fn set_app_identity(&self, identifier: &str, name: &str);
        fn show_system_notification(&self, notification: SystemNotification);
        fn dismiss_system_notification(&self, tag: &str) -> Task<()>;
        fn on_system_notification_response(&self, callback: Box<dyn FnMut(SystemNotificationResponse)>);
        fn compositor_name(&self) -> &'static str;
        fn graphical_environment(&self) -> Option<GraphicalEnvironment>;
        fn app_path(&self) -> Result<PathBuf>;
        fn path_for_auxiliary_executable(&self, name: &str) -> Result<PathBuf>;
        fn set_cursor_style(&self, style: CursorStyle);
        fn hide_cursor_until_mouse_moves(&self);
        fn is_cursor_visible(&self) -> bool;
        fn should_auto_hide_scrollbars(&self) -> bool;
        fn read_from_clipboard(&self) -> Option<ClipboardItem>;
        fn write_to_clipboard(&self, item: ClipboardItem);
        fn read_from_clipboard_async(&self) -> Task<Result<Option<ClipboardItem>, ClipboardReadError>>;
        fn read_from_primary(&self) -> Option<ClipboardItem>;
        fn write_to_primary(&self, item: ClipboardItem);
        fn write_credentials(&self, url: &str, username: &str, password: &[u8]) -> Task<Result<()>>;
        fn read_credentials(&self, url: &str) -> Task<Result<Option<(String, Vec<u8>)>>>;
        fn delete_credentials(&self, url: &str) -> Task<Result<()>>;
        fn keyboard_layout(&self) -> Box<dyn PlatformKeyboardLayout>;
        fn keyboard_mapper(&self) -> Rc<dyn PlatformKeyboardMapper>;
        fn on_keyboard_layout_change(&self, callback: Box<dyn FnMut()>);
    }
}
