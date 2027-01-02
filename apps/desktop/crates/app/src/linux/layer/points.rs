//! The two kinds of points: those of the desktop, which the window of GPUI
//! has, and those of the app. `in` goes from the desktop to the app, and `out`
//! goes back.

use gpui::{
    Bounds, Corners, Edges, FileDropEvent, Pixels, PlatformInput, Point, ScrollDelta, Size,
    WindowBounds, WindowInsets, px,
};

/// Nearer than this to a whole number, a value is that number. The windows of
/// GPUI have whole sides, and a division and a multiplication can miss them by
/// the last digit. Nobody sees so small a part of a point.
const NEAR: f32 = 1.0 / 512.0;

/// How many points of the desktop one point of the app has.
#[derive(Clone, Copy, Debug)]
pub struct Points(f32);

impl Points {
    pub fn now() -> Self {
        Self(crate::scale::factor())
    }

    pub fn side_in(self, side: Pixels) -> Pixels {
        self.change(side, |side| side / self.0)
    }

    pub fn side_out(self, side: Pixels) -> Pixels {
        self.change(side, |side| side * self.0)
    }

    fn change(self, side: Pixels, by: impl Fn(f32) -> f32) -> Pixels {
        if self.0 == 1.0 {
            return side;
        }
        let side = by(f32::from(side));
        let whole = side.round();
        px(if (side - whole).abs() < NEAR {
            whole
        } else {
            side
        })
    }

    pub fn point_in(self, at: Point<Pixels>) -> Point<Pixels> {
        at.map(|side| self.side_in(side))
    }

    pub fn point_out(self, at: Point<Pixels>) -> Point<Pixels> {
        at.map(|side| self.side_out(side))
    }

    pub fn size_in(self, size: Size<Pixels>) -> Size<Pixels> {
        size.map(|side| self.side_in(side))
    }

    pub fn size_out(self, size: Size<Pixels>) -> Size<Pixels> {
        size.map(|side| self.side_out(side))
    }

    pub fn bounds_in(self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        bounds.map(|side| self.side_in(side))
    }

    pub fn bounds_out(self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        bounds.map(|side| self.side_out(side))
    }

    pub fn place_in(self, place: WindowBounds) -> WindowBounds {
        match place {
            WindowBounds::Windowed(bounds) => WindowBounds::Windowed(self.bounds_in(bounds)),
            WindowBounds::Maximized(bounds) => WindowBounds::Maximized(self.bounds_in(bounds)),
            WindowBounds::Fullscreen(bounds) => WindowBounds::Fullscreen(self.bounds_in(bounds)),
        }
    }

    fn corners(radii: &Corners<Pixels>, by: impl Fn(Pixels) -> Pixels) -> Corners<Pixels> {
        Corners {
            top_left: by(radii.top_left),
            top_right: by(radii.top_right),
            bottom_right: by(radii.bottom_right),
            bottom_left: by(radii.bottom_left),
        }
    }

    pub fn corners_out(self, radii: Corners<Pixels>) -> Corners<Pixels> {
        Self::corners(&radii, |side| self.side_out(side))
    }

    pub fn insets_in(self, insets: WindowInsets) -> WindowInsets {
        let edges = |edges: &Edges<Pixels>| edges.map(|side| self.side_in(*side));
        WindowInsets {
            safe_area: edges(&insets.safe_area),
            ime: edges(&insets.ime),
            corner_radii: Self::corners(&insets.corner_radii, |side| self.side_in(side)),
        }
    }

    /// The width of the shadow. The system counts it in whole points, so the page
    /// inside of it has whole sides too, and a saved size never drifts.
    pub fn inset_out(self, inset: Pixels) -> Pixels {
        if self.0 == 1.0 {
            inset
        } else {
            self.side_out(inset).round()
        }
    }

    /// The pixels for each point.
    pub fn scale_in(self, scale: f32) -> f32 {
        scale * self.0
    }

    /// No arm takes "the rest", so an event that a new GPUI adds does not build
    /// until somebody looks at it.
    pub fn event_in(self, event: PlatformInput) -> PlatformInput {
        use PlatformInput as Input;
        let at = |place: &mut Point<Pixels>| *place = self.point_in(*place);
        let mut event = event;
        match &mut event {
            Input::KeyDown(_) | Input::KeyUp(_) | Input::ModifiersChanged(_) => {}
            Input::MouseDown(event) => at(&mut event.position),
            Input::MouseUp(event) => at(&mut event.position),
            Input::MousePressure(event) => at(&mut event.position),
            Input::MouseMove(event) => at(&mut event.position),
            Input::MouseExited(event) => at(&mut event.position),
            Input::Scroll(event) => {
                at(&mut event.position);
                // A wheel gives lines, and a touchpad gives points.
                if let ScrollDelta::Pixels(far) = &mut event.delta {
                    at(far);
                }
            }
            Input::Pinch(event) => at(&mut event.position),
            Input::LongPress(event) => {
                at(&mut event.start_position);
                at(&mut event.position);
            }
            Input::TouchDrag(event) => {
                at(&mut event.start_position);
                at(&mut event.position);
            }
            Input::BackGesture(event) => at(&mut event.start_position),
            Input::FileDrop(event) => match event {
                FileDropEvent::Entered { position, .. }
                | FileDropEvent::Pending { position }
                | FileDropEvent::Submit { position } => at(position),
                FileDropEvent::Exited | FileDropEvent::Ended => {}
            },
            Input::Touch(event) => {
                at(&mut event.position);
                if let Some(soon) = &mut event.predicted_position {
                    at(soon);
                }
            }
        }
        event
    }
}

#[cfg(test)]
mod tests {
    use gpui::{
        ExternalPaths, MouseDownEvent, MouseMoveEvent, ScrollEvent, TouchEvent, point, size,
    };

    use super::*;
    use crate::scale::STEPS;

    fn sizes() -> impl Iterator<Item = Points> {
        STEPS.into_iter().map(|step| Points(step as f32 / 100.0))
    }

    /// Automatic can give each percent, and not only those of the list.
    fn all_sizes() -> impl Iterator<Item = Points> {
        (80..=200_u16).map(|step| Points(f32::from(step) / 100.0))
    }

    #[test]
    fn nothing_changes_at_100_percent() {
        let points = Points(1.0);
        for side in [0.0, 0.1, 1.0 / 3.0, -7.0005, 19.999, 2559.999, 1.0e6] {
            assert_eq!(points.side_in(px(side)), px(side));
            assert_eq!(points.side_out(px(side)), px(side));
            assert_eq!(points.inset_out(px(side)), px(side));
        }
        for scale in [1.0, 1.25, 1.333_333_4, 2.0] {
            assert_eq!(points.scale_in(scale), scale);
        }
    }

    #[test]
    fn a_whole_side_of_the_desktop_comes_back_as_it_was() {
        for points in sizes().chain(all_sizes()) {
            for side in -4096..=16384_i16 {
                let side = px(f32::from(side));
                let back = points.side_out(points.side_in(side));
                assert_eq!(back, side, "{points:?}");
            }
        }
    }

    #[test]
    fn a_whole_side_of_the_app_comes_back_as_it_was() {
        for points in sizes().chain(all_sizes()) {
            for side in -2048..=8192_i16 {
                let side = px(f32::from(side));
                let back = points.side_in(points.side_out(side));
                assert_eq!(back, side, "{points:?}");
            }
        }
    }

    #[test]
    fn the_app_draws_each_pixel_of_the_window() {
        for points in all_sizes() {
            // The scales that desktops give.
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
                for side in 600..=3840_u16 {
                    let pixels = f32::from(side) * scale;
                    let inner = points.side_in(px(f32::from(side)));
                    let drawn = f32::from(inner) * points.scale_in(scale);
                    assert!((drawn - pixels).abs() < 0.01, "{points:?} {scale}");
                }
            }
        }
    }

    #[test]
    fn the_shadow_has_whole_points_of_the_desktop() {
        for points in all_sizes() {
            let inset = f32::from(points.inset_out(px(20.0)));
            assert_eq!(inset.fract(), 0.0);
            assert!((inset - 20.0 * points.0).abs() <= 0.5);
        }
    }

    #[test]
    fn each_place_of_an_event_gets_the_points_of_the_app() {
        let points = Points(1.25);
        let (there, here) = (point(px(125.0), px(-50.0)), point(px(100.0), px(-40.0)));
        let down = MouseDownEvent {
            position: there,
            ..MouseDownEvent::default()
        };
        let PlatformInput::MouseDown(down) = points.event_in(PlatformInput::MouseDown(down)) else {
            panic!("another event");
        };
        assert_eq!(down.position, here);

        let moved = MouseMoveEvent {
            position: there,
            ..MouseMoveEvent::default()
        };
        let PlatformInput::MouseMove(moved) = points.event_in(PlatformInput::MouseMove(moved))
        else {
            panic!("another event");
        };
        assert_eq!(moved.position, here);

        let touch = TouchEvent {
            position: there,
            predicted_position: Some(there),
            ..TouchEvent::default()
        };
        let PlatformInput::Touch(touch) = points.event_in(PlatformInput::Touch(touch)) else {
            panic!("another event");
        };
        assert_eq!(
            (touch.position, touch.predicted_position),
            (here, Some(here))
        );

        let drop = FileDropEvent::Entered {
            position: there,
            paths: ExternalPaths::default(),
        };
        let PlatformInput::FileDrop(FileDropEvent::Entered { position, .. }) =
            points.event_in(PlatformInput::FileDrop(drop))
        else {
            panic!("another event");
        };
        assert_eq!(position, here);
    }

    #[test]
    fn a_touchpad_scrolls_points_and_a_wheel_scrolls_lines() {
        let points = Points(2.0);
        let turned = |delta| {
            let event = ScrollEvent {
                position: point(px(20.0), px(10.0)),
                delta,
                ..ScrollEvent::default()
            };
            let PlatformInput::Scroll(event) = points.event_in(PlatformInput::Scroll(event)) else {
                panic!("another event");
            };
            assert_eq!(event.position, point(px(10.0), px(5.0)));
            event.delta
        };
        let ScrollDelta::Pixels(far) = turned(ScrollDelta::Pixels(point(px(0.0), px(-30.0))))
        else {
            panic!("no points");
        };
        assert_eq!(far.y, px(-15.0));
        let ScrollDelta::Lines(lines) = turned(ScrollDelta::Lines(point(0.0, -3.0))) else {
            panic!("no lines");
        };
        assert_eq!(lines.y, -3.0);
    }

    #[test]
    fn a_place_keeps_its_kind() {
        let points = Points(1.5);
        let there = Bounds::new(point(px(-30.0), px(15.0)), size(px(1500.0), px(900.0)));
        let here = Bounds::new(point(px(-20.0), px(10.0)), size(px(1000.0), px(600.0)));
        for kind in [
            WindowBounds::Windowed,
            WindowBounds::Maximized,
            WindowBounds::Fullscreen,
        ] {
            assert_eq!(points.place_in(kind(there)), kind(here));
        }
        assert_eq!(points.bounds_out(here), there);
    }
}
