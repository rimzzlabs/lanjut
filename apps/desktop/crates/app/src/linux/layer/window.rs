//! The window of GPUI, with the points of the app.

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use futures_channel::oneshot;
use gpui::{
    A11yCallbacks, Bounds, Capslock, Corners, Decorations, DispatchEventResult,
    ExternalDragPayload, GpuSpecs, KeybindingKeystroke, Modifiers, Pixels, PlatformAtlas,
    PlatformDisplay, PlatformInput, PlatformInputHandler, PlatformWindow, Point, PromptButton,
    PromptLevel, RequestFrameOptions, ResizeEdge, Result, Scene, Size, SystemWindowTab,
    TextInputConfiguration, TextInputStateChange, WindowAppearance, WindowBackgroundAppearance,
    WindowBounds, WindowControlArea, WindowControls, WindowDecorations, WindowInsets,
    WindowVisibility,
};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle, WindowHandle,
};
use serde_json::Value;

use super::input::with_system;
use super::pass;
use super::points::Points;

pub(super) struct Layer(pub(super) Box<dyn PlatformWindow>);

impl HasWindowHandle for Layer {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}

impl HasDisplayHandle for Layer {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.0.display_handle()
    }
}

impl PlatformWindow for Layer {
    fn bounds(&self) -> Bounds<Pixels> {
        Points::now().bounds_in(self.0.bounds())
    }

    fn window_bounds(&self) -> WindowBounds {
        Points::now().place_in(self.0.window_bounds())
    }

    fn inner_window_bounds(&self) -> WindowBounds {
        Points::now().place_in(self.0.inner_window_bounds())
    }

    fn content_size(&self) -> Size<Pixels> {
        Points::now().size_in(self.0.content_size())
    }

    fn visual_viewport_bounds(&self) -> Bounds<Pixels> {
        Points::now().bounds_in(self.0.visual_viewport_bounds())
    }

    fn resize(&mut self, size: Size<Pixels>) {
        self.0.resize(Points::now().size_out(size));
    }

    /// The pixels for each point of the app.
    fn scale_factor(&self) -> f32 {
        Points::now().scale_in(self.0.scale_factor())
    }

    /// GPUI asks for it each time that the window comes to another screen. Only
    /// this call knows the pixels of a screen in Wayland.
    fn display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        let display = self.0.display()?;
        let handle = self.0.display_handle().ok().map(|handle| handle.as_raw());
        if let Some(RawDisplayHandle::Wayland(_)) = handle {
            crate::scale::see_screen(display.bounds().size, self.0.scale_factor());
        }
        Some(display)
    }

    fn mouse_position(&self) -> Point<Pixels> {
        Points::now().point_in(self.0.mouse_position())
    }

    fn on_input(&self, mut callback: Box<dyn FnMut(PlatformInput) -> DispatchEventResult>) {
        self.0.on_input(Box::new(move |event| {
            callback(Points::now().event_in(event))
        }));
    }

    fn on_resize(&self, mut callback: Box<dyn FnMut(Size<Pixels>, f32)>) {
        self.0.on_resize(Box::new(move |size, scale| {
            let points = Points::now();
            callback(points.size_in(size), points.scale_in(scale));
        }));
    }

    fn on_hit_test_native_view(
        &self,
        mut callback: Box<dyn FnMut(Point<Pixels>) -> Option<gpui::NativeViewId>>,
    ) {
        self.0
            .on_hit_test_native_view(Box::new(move |at| callback(Points::now().point_in(at))));
    }

    fn insets(&self) -> WindowInsets {
        Points::now().insets_in(self.0.insets())
    }

    fn on_insets_changed(&self, mut callback: Box<dyn FnMut(WindowInsets)>) {
        self.0.on_insets_changed(Box::new(move |insets| {
            callback(Points::now().insets_in(insets));
        }));
    }

    /// From here on the window of GPUI asks the text field by itself.
    fn set_input_handler(&mut self, input_handler: PlatformInputHandler) {
        with_system(true);
        self.0.set_input_handler(input_handler);
    }

    fn take_input_handler(&mut self) -> Option<PlatformInputHandler> {
        with_system(false);
        self.0.take_input_handler()
    }

    fn update_ime_position(&self, bounds: Bounds<Pixels>) {
        self.0.update_ime_position(Points::now().bounds_out(bounds));
    }

    fn show_window_menu(&self, position: Point<Pixels>) {
        self.0.show_window_menu(Points::now().point_out(position));
    }

    fn set_exclusive_zone(&self, zone: Pixels) {
        self.0.set_exclusive_zone(Points::now().side_out(zone));
    }

    fn set_input_region(&self, region: Option<&[Bounds<Pixels>]>) {
        let points = Points::now();
        let region: Option<Vec<_>> =
            region.map(|parts| parts.iter().map(|part| points.bounds_out(*part)).collect());
        self.0.set_input_region(region.as_deref());
    }

    fn set_client_inset(&self, inset: Pixels) {
        self.0.set_client_inset(Points::now().inset_out(inset));
    }

    fn set_client_corner_radii(&self, radii: Corners<Pixels>) {
        self.0
            .set_client_corner_radii(Points::now().corners_out(radii));
    }

    fn set_title(&mut self, title: &str) {
        self.0.set_title(title);
    }

    fn set_app_id(&mut self, app_id: &str) {
        self.0.set_app_id(app_id);
    }

    fn set_edited(&mut self, edited: bool) {
        self.0.set_edited(edited);
    }

    fn set_text_input_configuration(&mut self, configuration: TextInputConfiguration) {
        self.0.set_text_input_configuration(configuration);
    }

    fn map_window(&mut self) -> Result<()> {
        self.0.map_window()
    }

    pass! {
        fn is_maximized(&self) -> bool;
        fn on_visual_viewport_changed(&self, callback: Box<dyn FnMut()>);
        fn prepare_frame(&self) -> bool;
        fn appearance(&self) -> WindowAppearance;
        fn modifiers(&self) -> Modifiers;
        fn capslock(&self) -> Capslock;
        fn prompt(&self, level: PromptLevel, msg: &str, detail: Option<&str>, answers: &[PromptButton]) -> Option<oneshot::Receiver<usize>>;
        fn activate(&self);
        fn request_attention(&self);
        fn is_active(&self) -> bool;
        fn visibility(&self) -> WindowVisibility;
        fn is_hovered(&self) -> bool;
        fn background_appearance(&self) -> WindowBackgroundAppearance;
        fn set_background_appearance(&self, background_appearance: WindowBackgroundAppearance);
        fn minimize(&self);
        fn zoom(&self);
        fn toggle_fullscreen(&self);
        fn is_fullscreen(&self) -> bool;
        fn debug_state(&self) -> Value;
        fn frame_waker(&self) -> Option<Rc<dyn Fn()>>;
        fn on_request_frame(&self, callback: Box<dyn FnMut(RequestFrameOptions)>);
        fn on_active_status_change(&self, callback: Box<dyn FnMut(bool)>);
        fn on_visibility_change(&self, callback: Box<dyn FnMut(WindowVisibility)>);
        fn on_hover_status_change(&self, callback: Box<dyn FnMut(bool)>);
        fn on_moved(&self, callback: Box<dyn FnMut()>);
        fn on_display_changed(&self, callback: Box<dyn FnMut()>);
        fn on_should_close(&self, callback: Box<dyn FnMut() -> bool>);
        fn on_hit_test_window_control(&self, callback: Box<dyn FnMut() -> Option<WindowControlArea>>);
        fn on_close(&self, callback: Box<dyn FnOnce()>);
        fn set_focused_native_view(&self, id: Option<gpui::NativeViewId>);
        fn on_native_view_focused(&self, callback: Box<dyn FnMut(gpui::NativeViewId)>);
        fn on_key_down_before_native_view(&self, callback: Box<dyn FnMut(gpui::KeyDownEvent) -> bool>);
        fn on_appearance_changed(&self, callback: Box<dyn FnMut()>);
        fn on_button_layout_changed(&self, callback: Box<dyn FnMut()>);
        fn draw(&self, scene: &Scene);
        fn schedule_frame(&self);
        fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas>;
        fn is_subpixel_rendering_supported(&self) -> bool;
        fn get_title(&self) -> String;
        fn tabbed_windows(&self) -> Option<Vec<SystemWindowTab>>;
        fn tab_bar_visible(&self) -> bool;
        fn set_document_path(&self, path: Option<&Path>);
        fn can_preview_files(&self) -> bool;
        fn preview_file(&self, path: &Path, dismiss_keystrokes: Vec<KeybindingKeystroke>);
        fn toggle_simple_fullscreen(&self);
        fn is_simple_fullscreen(&self) -> bool;
        fn show_character_palette(&self);
        fn titlebar_double_click(&self, is_resizable: bool, is_minimizable: bool);
        fn on_move_tab_to_new_window(&self, callback: Box<dyn FnMut()>);
        fn on_merge_all_windows(&self, callback: Box<dyn FnMut()>);
        fn on_select_previous_tab(&self, callback: Box<dyn FnMut()>);
        fn on_select_next_tab(&self, callback: Box<dyn FnMut()>);
        fn on_toggle_tab_bar(&self, callback: Box<dyn FnMut()>);
        fn merge_all_windows(&self);
        fn move_tab_to_new_window(&self);
        fn toggle_window_tab_overview(&self);
        fn set_tabbing_identifier(&self, identifier: Option<String>);
        fn native_window_state(&self) -> Option<Vec<u8>>;
        fn restore_native_window_state(&self, state: &[u8]);
        fn request_decorations(&self, decorations: WindowDecorations);
        fn start_window_move(&self);
        fn can_start_external_drag(&self) -> bool;
        fn start_external_drag(&self, payload: &ExternalDragPayload) -> bool;
        fn start_window_resize(&self, edge: ResizeEdge);
        fn set_exclusive_edge(&self, edge: gpui::layer_shell::Anchor);
        fn window_decorations(&self) -> Decorations;
        fn window_controls(&self) -> WindowControls;
        fn gpu_specs(&self) -> Option<GpuSpecs>;
        fn set_back_handler(&self, callback: Box<dyn FnMut()>);
        fn set_back_enabled(&self, enabled: bool);
        fn show_soft_keyboard(&self);
        fn hide_soft_keyboard(&self);
        fn text_input_state_changed(&self, change: TextInputStateChange);
        fn play_system_bell(&self);
        fn a11y_init(&self, callbacks: A11yCallbacks);
        fn a11y_tree_update(&self, tree_update: gpui::accesskit::TreeUpdate);
        fn a11y_update_window_bounds(&self);
    }
}
