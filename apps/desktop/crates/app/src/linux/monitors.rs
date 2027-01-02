//! What GPUI does not say about X11: the single monitors of a desktop, and a
//! new least size of an open window.

use gpui::{Bounds, Pixels, Point, Size, Window, point, px, size};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::connection::Connection as _;
use x11rb::properties::WmSizeHints;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

/// A monitor, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Monitor {
    place: Bounds<Pixels>,
    first: bool,
}

/// The X server, over a connection of our own.
pub struct Server {
    connection: RustConnection,
    root: u32,
    /// All the monitors together.
    pub whole: Size<Pixels>,
}

impl Server {
    pub fn new() -> Option<Self> {
        let (connection, screen) = RustConnection::connect(None).ok()?;
        let screen = connection.setup().roots.get(screen)?;
        let whole = size(
            px(f32::from(screen.width_in_pixels)),
            px(f32::from(screen.height_in_pixels)),
        );
        let root = screen.root;
        Some(Self {
            connection,
            root,
            whole,
        })
    }

    /// The pixels of the monitor at a place, or of the first one.
    pub fn monitor(&self, at: Option<Point<Pixels>>) -> Option<Size<Pixels>> {
        let answer = self.connection.randr_get_monitors(self.root, true).ok()?;
        let monitors: Vec<_> = answer
            .reply()
            .ok()?
            .monitors
            .into_iter()
            .map(|monitor| Monitor {
                place: Bounds::new(
                    point(px(f32::from(monitor.x)), px(f32::from(monitor.y))),
                    size(px(f32::from(monitor.width)), px(f32::from(monitor.height))),
                ),
                first: monitor.primary,
            })
            .collect();
        Some(pick(&monitors, at)?.place.size)
    }

    /// Gives an open window another least size, in pixels. GPUI can only give it
    /// one as it opens.
    pub fn set_least(&self, window: &Window, least: Size<Pixels>) -> Option<()> {
        let number = match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Xcb(handle) => handle.window.get(),
            RawWindowHandle::Xlib(handle) => u32::try_from(handle.window).ok()?,
            _ => return None,
        };
        let hints = WmSizeHints::get_normal_hints(&self.connection, number);
        let mut hints = hints.ok()?.reply().ok()??;
        let side = |side: Pixels| f32::from(side).round() as i32;
        hints.min_size = Some((side(least.width), side(least.height)));
        hints.set_normal_hints(&self.connection, number).ok()?;
        // The answer shows that the server has it. Nothing else flushes here.
        self.connection.get_input_focus().ok()?.reply().ok()?;
        Some(())
    }
}

fn pick(monitors: &[Monitor], at: Option<Point<Pixels>>) -> Option<Monitor> {
    at.and_then(|at| monitors.iter().find(|monitor| monitor.place.contains(&at)))
        .or_else(|| monitors.iter().find(|monitor| monitor.first))
        .or_else(|| monitors.first())
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_on_the_monitor_under_its_middle() {
        let monitor = |x, width, first| Monitor {
            place: Bounds::new(point(px(x), px(0.0)), size(px(width), px(1080.0))),
            first,
        };
        let (left, right) = (monitor(0.0, 1920.0, false), monitor(1920.0, 2560.0, true));
        let both = [left, right];
        let at = |x: f32| Some(point(px(x), px(500.0)));
        assert_eq!(pick(&both, at(1900.0)), Some(left));
        assert_eq!(pick(&both, at(1940.0)), Some(right));
        // Beside all of them, and before there is a window.
        assert_eq!(pick(&both, at(9000.0)), Some(right));
        assert_eq!(pick(&both, None), Some(right));
        assert_eq!(pick(&[left], None), Some(left));
        assert_eq!(pick(&[], None), None);
    }
}
