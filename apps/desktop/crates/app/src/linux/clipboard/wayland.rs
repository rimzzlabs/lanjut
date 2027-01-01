//! The clipboard of Wayland. Only the program with the keyboard can read or
//! write it, and the compositor knows a program by its connection. So this
//! joins the connection of GPUI, with a queue of events of its own.
//!
//! GNOME tells only one data device of a program what is on the clipboard, and
//! gives it the files that are dropped on a window. GPUI needs both. So no
//! device of this module stays: each copy and each paste makes one, and
//! releases it.

use std::ffi::c_void;
use std::io::pipe;
use std::mem::{ManuallyDrop, forget};
use std::os::fd::AsFd as _;
use std::ptr::NonNull;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use gpui::Window;
use raw_window_handle::{HasDisplayHandle as _, RawDisplayHandle};
use wayland_client::backend::Backend;
use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::{
    wl_callback::{self, WlCallback},
    wl_data_device::{self, WlDataDevice},
    wl_data_device_manager::WlDataDeviceManager,
    wl_data_offer::{self, WlDataOffer},
    wl_data_source::{self, WlDataSource},
    wl_keyboard::{self, WlKeyboard},
    wl_pointer::{self, WlPointer},
    wl_registry::{self, WlRegistry},
    wl_seat::{self, WlSeat},
};
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy as _, QueueHandle, WEnum, delegate_noop,
    event_created_child,
};

use super::{Content, HTML, TAKES, TEXT, all_of, aside, give, own_type, within, x11};

/// How long the window waits for the thread of this module.
const SOON: Duration = Duration::from_millis(200);

/// The connection of GPUI. It stays open until the app quits.
#[derive(Clone, Copy)]
struct Display(NonNull<c_void>);

impl Display {
    #[allow(unsafe_code)] // libwayland takes a guest by the pointer only.
    fn join(self) -> Connection {
        // SAFETY: the pointer is the open connection of the window, from GPUI.
        // GPUI closes it after `on_app_quit`, and `close` ends this guest before
        // that. What `close` cannot end in time never frees anything.
        let backend = unsafe { Backend::from_foreign_display(self.0.as_ptr().cast()) };
        Connection::from_backend(backend)
    }
}

type Shared<T> = Arc<Mutex<T>>;

fn replace<T>(shared: &Shared<T>, value: T) -> T {
    std::mem::replace(
        &mut *shared.lock().unwrap_or_else(PoisonError::into_inner),
        value,
    )
}

fn get<T: Clone>(shared: &Shared<T>) -> T {
    shared
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// What is on the clipboard, and the names of its types.
#[derive(Clone)]
struct Offer {
    offer: WlDataOffer,
    kinds: Vec<String>,
}

/// What the thread of the clipboard tells the window.
#[derive(Clone, Default)]
struct Seen {
    /// The number of the last press. The compositor takes a copy only with it.
    press: Shared<Option<u32>>,
    told: Shared<Told>,
}

/// What a new device heard of the clipboard.
#[derive(Clone, Default)]
enum Told {
    #[default]
    Nothing,
    Empty,
    Has(Offer),
}

/// What the thread of the clipboard does: it remembers what it saw, and it
/// gives a copy to the programs that ask for it.
struct Server {
    seen: Seen,
    coming: Vec<Offer>,
    ends: bool,
}

/// What the thread answers.
enum Ask {
    /// All that came before is read.
    IsReady(Sender<()>),
    End,
}

/// What another program gets. Each source has the same one, because only the
/// last copy is on the clipboard.
type Current = Shared<Option<Arc<Content>>>;

struct Objects {
    connection: Connection,
    queue: QueueHandle<Server>,
    manager: WlDataDeviceManager,
    seat: WlSeat,
}

pub(super) struct Clipboard {
    /// Freed in `close` only, while the connection is still open.
    objects: ManuallyDrop<Objects>,
    /// Says if the thread ended because it was asked to.
    ended: Receiver<bool>,
    seen: Seen,
    current: Current,
    /// The sources of the last copy, and its press.
    last: (Vec<WlDataSource>, Option<u32>),
}

fn bind(
    globals: &GlobalList,
    queue: &QueueHandle<Server>,
) -> Option<(WlDataDeviceManager, WlSeat)> {
    // The first version of a seat has all that this needs. The third one of
    // the manager can release a device.
    let manager = globals.bind(queue, 3..=3, ()).ok()?;
    Some((manager, globals.bind(queue, 1..=1, ()).ok()?))
}

impl Clipboard {
    pub(super) fn open(window: &Window) -> Option<Self> {
        let RawDisplayHandle::Wayland(handle) = window.display_handle().ok()?.as_raw() else {
            return None;
        };
        let connection = Display(handle.display).join();
        let (globals, events) = registry_queue_init::<Server>(&connection).ok()?;
        let queue = events.handle();
        let (manager, seat) = bind(&globals, &queue)?;
        let seen = Seen::default();
        let server = Server {
            seen: seen.clone(),
            coming: Vec::new(),
            ends: false,
        };
        let (end, ended) = mpsc::channel();
        connection.flush().ok()?;
        let thread = thread::Builder::new().name("Clipboard of Wayland".into());
        thread
            .spawn(move || {
                let asked = serve(server, events);
                end.send(asked).ok();
            })
            .ok()?;
        Some(Self {
            objects: ManuallyDrop::new(Objects {
                connection,
                queue,
                manager,
                seat,
            }),
            ended,
            seen,
            current: Shared::default(),
            last: (Vec::new(), None),
        })
    }

    /// Ends the thread, so that GPUI can close the connection.
    pub(super) fn close(mut self) {
        self.last.0.clear();
        let objects = ManuallyDrop::into_inner(self.objects);
        let connection = &objects.connection;
        connection.display().sync(&objects.queue, Ask::End);
        connection.flush().ok();
        // A thread that still runs, or a connection that broke, is left as it
        // is. The process ends now anyway.
        if self.ended.recv_timeout(SOON) != Ok(true) {
            forget(objects);
        }
    }

    /// Waits until the thread has read all that came so far. GPUI can hear of a
    /// press a moment before the thread does.
    fn catch_up(&self) -> Option<()> {
        let (ready, is_ready) = mpsc::channel();
        let Objects {
            connection, queue, ..
        } = &*self.objects;
        connection.display().sync(queue, Ask::IsReady(ready));
        connection.flush().ok()?;
        is_ready.recv_timeout(SOON).ok()
    }

    /// `write` is the copy of GPUI, with the same press. Some compositors keep
    /// the first copy of a press, and others the last one. So this goes before
    /// and after it.
    pub(super) fn copy(&mut self, content: Content, write: impl FnOnce()) {
        let Some(press) = self.catch_up().and_then(|()| get(&self.seen.press)) else {
            return write();
        };
        replace(&self.current, Some(Arc::new(content)));
        let Objects {
            connection,
            queue,
            manager,
            seat,
        } = &*self.objects;
        let device = manager.get_data_device(seat, queue, ());
        let offer = || {
            let source = manager.create_data_source(queue, Arc::clone(&self.current));
            source.offer(HTML.into());
            for kind in TEXT {
                source.offer(kind.into());
            }
            source.offer(own_type());
            device.set_selection(Some(&source), press);
            source
        };
        let first = offer();
        write();
        let second = offer();
        device.release();
        connection.flush().ok();
        // With the same press again, one of the old ones can still be the copy.
        if self.last.1 != Some(press) {
            for source in self.last.0.drain(..) {
                source.destroy();
            }
        }
        self.last.0.extend([first, second]);
        self.last.1 = Some(press);
    }

    /// What another program has under this type. Some compositors say at once what is on the
    /// clipboard to a new device. GNOME waits until the app gets the keyboard
    /// again, but it gives the same clipboard to the programs of X11.
    pub(super) fn read(&self, kind: &'static str, time: Duration) -> Option<Vec<u8>> {
        let Objects {
            connection,
            queue,
            manager,
            seat,
        } = &*self.objects;
        replace(&self.seen.told, Told::Nothing);
        let device = manager.get_data_device(seat, queue, ());
        let is_read = self.catch_up();
        device.release();
        is_read?;
        let end = Instant::now() + time;
        match replace(&self.seen.told, Told::Nothing) {
            Told::Nothing => within(time, move || x11::read(kind, end)),
            Told::Empty => None,
            Told::Has(Offer { offer, kinds }) => {
                let from = gives(&kinds, kind).then(|| {
                    let (from, to) = pipe().ok()?;
                    offer.receive(kind.into(), to.as_fd());
                    Some(from)
                });
                offer.destroy();
                connection.flush().ok()?;
                // Only the other program can write now, so its end ends this.
                let from = from??;
                within(time, move || all_of(from.into(), end))
            }
        }
    }
}

/// Runs until the app quits. Says if it was asked to end.
fn serve(mut server: Server, mut events: EventQueue<Server>) -> bool {
    while !server.ends {
        if events.blocking_dispatch(&mut server).is_err() {
            // GPUI can close the broken connection at any time.
            forget(events);
            return false;
        }
    }
    true
}

impl Dispatch<WlCallback, Ask> for Server {
    fn event(
        server: &mut Self,
        _: &WlCallback,
        _: wl_callback::Event,
        ask: &Ask,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match ask {
            Ask::IsReady(ready) => {
                ready.send(()).ok();
            }
            Ask::End => server.ends = true,
        }
    }
}

impl Dispatch<WlSeat, ()> for Server {
    fn event(
        _: &mut Self,
        seat: &WlSeat,
        event: wl_seat::Event,
        (): &(),
        _: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        if let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(has),
        } = event
        {
            if has.contains(wl_seat::Capability::Keyboard) {
                seat.get_keyboard(queue, ());
            }
            if has.contains(wl_seat::Capability::Pointer) {
                seat.get_pointer(queue, ());
            }
        }
    }
}

impl Dispatch<WlKeyboard, ()> for Server {
    fn event(
        server: &mut Self,
        _: &WlKeyboard,
        event: wl_keyboard::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_keyboard::Event::Key {
            serial,
            state: WEnum::Value(wl_keyboard::KeyState::Pressed),
            ..
        } = event
        {
            replace(&server.seen.press, Some(serial));
        }
    }
}

impl Dispatch<WlPointer, ()> for Server {
    fn event(
        server: &mut Self,
        _: &WlPointer,
        event: wl_pointer::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_pointer::Event::Button {
            serial,
            state: WEnum::Value(wl_pointer::ButtonState::Pressed),
            ..
        } = event
        {
            replace(&server.seen.press, Some(serial));
        }
    }
}

impl Dispatch<WlDataSource, Current> for Server {
    fn event(
        _: &mut Self,
        source: &WlDataSource,
        event: wl_data_source::Event,
        current: &Current,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_data_source::Event::Send { mime_type, fd } => {
                let content = get(current);
                aside(move || {
                    let bytes = content
                        .as_ref()
                        .and_then(|content| content.bytes(&mime_type));
                    give(fd, bytes.unwrap_or_default(), Instant::now() + TAKES);
                });
            }
            wl_data_source::Event::Cancelled => source.destroy(),
            _ => {}
        }
    }
}

impl Dispatch<WlDataDevice, ()> for Server {
    fn event(
        server: &mut Self,
        _: &WlDataDevice,
        event: wl_data_device::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_data_device::Event::DataOffer { id } => server.coming.push(Offer {
                offer: id,
                kinds: Vec::new(),
            }),
            wl_data_device::Event::Selection { id } => {
                let has = |id| server.coming.iter().position(|other| other.offer == id);
                let offer = id.and_then(has).map(|at| server.coming.swap_remove(at));
                let told = offer.map_or(Told::Empty, Told::Has);
                if let Told::Has(old) = replace(&server.seen.told, told) {
                    old.offer.destroy();
                }
            }
            _ => {}
        }
    }

    event_created_child!(Server, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlDataOffer, ()> for Server {
    fn event(
        server: &mut Self,
        offer: &WlDataOffer,
        event: wl_data_offer::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let coming = server.coming.iter_mut().find(|other| other.offer == *offer);
        if let (Some(coming), wl_data_offer::Event::Offer { mime_type }) = (coming, event) {
            coming.kinds.push(mime_type);
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Server {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Server: ignore WlDataDeviceManager);

/// If another program has this type. GPUI gives its own copy from the thread
/// that reads here, so a read of it would wait for itself.
fn gives(kinds: &[String], kind: &str) -> bool {
    !kinds.contains(&own_type()) && kinds.iter().any(|other| other == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paste_takes_the_html_of_other_programs_only() {
        let kinds = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        let other: Vec<String> = kinds(&["text/plain", HTML]);
        assert!(gives(&other, HTML));
        assert!(!gives(&kinds(&["text/plain", "image/png"]), HTML));
        assert!(!gives(&kinds(&["text/plain", HTML, &own_type()]), HTML));
    }
}
