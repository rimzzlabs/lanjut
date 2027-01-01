//! The clipboard of X11. A window owns it, and gives it to each program that
//! asks. The window of GPUI gives plain text only, so a copy with format gets
//! a window of its own, on a connection of its own.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use gpui::ClipboardItem;
use x11rb::connection::{Connection as _, RequestConnection as _};
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ConnectionExt as _, CreateWindowAux, EventMask, PropMode, Property,
    SELECTION_NOTIFY_EVENT, SelectionNotifyEvent, SelectionRequestEvent, Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;
use x11rb::{COPY_DEPTH_FROM_PARENT, COPY_FROM_PARENT, CURRENT_TIME, NONE};

use super::{Content, MOST, own_type};

x11rb::atom_manager! {
    Atoms: AtomCookies {
        CLIPBOARD,
        TARGETS,
        INCR,
        HTML: b"text/html",
        UTF8_STRING,
        TEXT_UTF8: b"text/plain;charset=utf-8",
        TEXT_UTF8_LARGE: b"text/plain;charset=UTF-8",
        TEXT_PLAIN: b"text/plain",
        // Where the other program puts the data on the window of a read.
        LANJUT_CLIPBOARD,
    }
}

/// A window that nobody sees.
struct Place {
    connection: RustConnection,
    window: Window,
    atoms: Atoms,
}

impl Place {
    fn new() -> Option<Self> {
        let (connection, screen) = RustConnection::connect(None).ok()?;
        let atoms = Atoms::new(&connection).ok()?.reply().ok()?;
        let window = connection.generate_id().ok()?;
        let root = connection.setup().roots.get(screen)?.root;
        let hears = CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        connection
            .create_window(
                COPY_DEPTH_FROM_PARENT,
                window,
                root,
                0,
                0,
                1,
                1,
                0,
                WindowClass::INPUT_OUTPUT,
                COPY_FROM_PARENT,
                &hears,
            )
            .ok()?;
        connection.flush().ok()?;
        Some(Self {
            connection,
            window,
            atoms,
        })
    }

    fn is_owner(&self) -> bool {
        let owner = self.connection.get_selection_owner(self.atoms.CLIPBOARD);
        let owner = owner.ok().and_then(|owner| owner.reply().ok());
        owner.is_some_and(|owner| owner.owner == self.window)
    }

    /// Asks the other program for its data, and waits for all of it.
    fn take(&self, kind: Atom, format: u8, end: Instant) -> Option<Vec<u8>> {
        let Self {
            connection,
            window,
            atoms,
        } = self;
        let property = atoms.LANJUT_CLIPBOARD;
        connection
            .convert_selection(*window, atoms.CLIPBOARD, kind, property, CURRENT_TIME)
            .ok()?;
        connection.flush().ok()?;
        // A read takes the data off the window, which asks for the next part.
        let take = || {
            let most = u32::try_from(MOST / 4).ok()? + 1;
            let data = connection.get_property(true, *window, property, AtomEnum::ANY, 0, most);
            data.ok()?.reply().ok()
        };
        let mut parts: Option<Vec<u8>> = None;
        while Instant::now() < end {
            match connection.poll_for_event().ok()? {
                None => thread::sleep(Duration::from_millis(2)),
                Some(Event::SelectionNotify(notice)) if parts.is_none() => {
                    if notice.property == NONE {
                        return None;
                    }
                    let data = take()?;
                    if data.type_ != atoms.INCR {
                        let fits = data.format == format && data.bytes_after == 0;
                        let fits = fits && !data.value.is_empty() && data.value.len() <= MOST;
                        return fits.then_some(data.value);
                    }
                    parts = Some(Vec::new());
                }
                Some(Event::PropertyNotify(change))
                    if change.atom == property && change.state == Property::NEW_VALUE =>
                {
                    let Some(whole) = &mut parts else { continue };
                    let part = take()?;
                    if part.value.is_empty() {
                        return parts.filter(|whole| !whole.is_empty());
                    }
                    whole.extend(part.value);
                    if part.format != format || whole.len() > MOST {
                        return None;
                    }
                }
                Some(_) => {}
            }
        }
        None
    }
}

/// A copy, for other programs and for this app.
type Held = Option<(Content, ClipboardItem)>;

struct Owner {
    place: Place,
    held: Mutex<Held>,
}

impl Owner {
    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn take(&self, content: Content, item: ClipboardItem) -> bool {
        let Place {
            connection,
            window,
            atoms,
        } = &self.place;
        let mut held = self.held();
        *held = Some((content, item));
        let asked = connection.set_selection_owner(*window, atoms.CLIPBOARD, CURRENT_TIME);
        let is_ours = asked.is_ok() && self.place.is_owner();
        if !is_ours {
            *held = None;
        }
        is_ours
    }

    /// Gives the copy to the programs that ask, until the connection ends.
    fn serve(&self) {
        while let Ok(event) = self.place.connection.wait_for_event() {
            match event {
                Event::SelectionRequest(request) => self.answer(&request),
                Event::SelectionClear(_) => {
                    // A new copy of this app can be there already.
                    let mut held = self.held();
                    if !self.place.is_owner() {
                        *held = None;
                    }
                }
                _ => {}
            }
        }
    }

    fn answer(&self, request: &SelectionRequestEvent) {
        let connection = &self.place.connection;
        // An old program names no property, and means the name of the type.
        let property = match request.property {
            NONE => request.target,
            property => property,
        };
        let is_given = self.put(request, property);
        let notice = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: request.time,
            requestor: request.requestor,
            selection: request.selection,
            target: request.target,
            property: if is_given { property } else { NONE },
        };
        connection
            .send_event(false, request.requestor, EventMask::NO_EVENT, notice)
            .ok();
        connection.flush().ok();
    }

    /// Puts what a program asks for on its window.
    fn put(&self, request: &SelectionRequestEvent, property: Atom) -> bool {
        let Place {
            connection, atoms, ..
        } = &self.place;
        let held = self.held();
        let Some((content, _)) = held.as_ref() else {
            return false;
        };
        let texts = [
            atoms.UTF8_STRING,
            atoms.TEXT_UTF8,
            atoms.TEXT_UTF8_LARGE,
            atoms.TEXT_PLAIN,
        ];
        let (to, target) = (request.requestor, request.target);
        if target == atoms.TARGETS {
            let mut targets = vec![atoms.TARGETS, atoms.HTML];
            targets.extend(texts);
            let kind = AtomEnum::ATOM;
            return connection
                .change_property32(PropMode::REPLACE, to, property, kind, &targets)
                .is_ok();
        }
        let bytes = if target == atoms.HTML {
            content.html.as_bytes()
        } else if texts.contains(&target) {
            content.text.as_bytes()
        } else {
            return false;
        };
        // The request has a head of some bytes too.
        bytes.len() + 64 <= connection.maximum_request_bytes()
            && connection
                .change_property8(PropMode::REPLACE, to, property, target, bytes)
                .is_ok()
    }
}

#[derive(Default)]
pub(super) struct Clipboard(Option<Arc<Owner>>);

impl Clipboard {
    fn owner(&mut self) -> Option<&Arc<Owner>> {
        if self.0.is_none() {
            let owner = Arc::new(Owner {
                place: Place::new()?,
                held: Mutex::new(None),
            });
            let server = Arc::clone(&owner);
            let thread = thread::Builder::new().name("Clipboard of X11".into());
            thread.spawn(move || server.serve()).ok()?;
            self.0 = Some(owner);
        }
        self.0.as_ref()
    }

    /// Takes the clipboard. Says if that worked.
    pub(super) fn copy(&mut self, content: Content, item: ClipboardItem) -> bool {
        let Some(owner) = self.owner().map(Arc::clone) else {
            return false;
        };
        let is_ours = owner.take(content, item);
        if !is_ours {
            self.0 = None;
        }
        is_ours
    }

    /// The copy of this app, while it is on the clipboard.
    pub(super) fn own(&self) -> Option<ClipboardItem> {
        let owner = self.0.as_ref()?;
        let held = owner.held();
        let (_, item) = held.as_ref()?;
        owner.place.is_owner().then(|| item.clone())
    }
}

/// What another program has under this type.
pub(super) fn read(kind: &str, end: Instant) -> Option<Vec<u8>> {
    let place = Place::new()?;
    let atom = |name: &str| {
        let atom = place.connection.intern_atom(false, name.as_bytes());
        Some(atom.ok()?.reply().ok()?.atom)
    };
    let (kind, own) = (atom(kind)?, atom(&own_type())?);
    let targets = place.take(place.atoms.TARGETS, 32, end)?;
    let has = |kind: Atom| targets.as_chunks().0.contains(&kind.to_ne_bytes());
    // Nobody gives a copy of GPUI in Wayland while the window waits here.
    if has(own) || !has(kind) {
        return None;
    }
    place.take(kind, 8, end)
}
