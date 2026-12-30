//! The name, the headline, the contacts, and the photo.

use super::rows::{Row, aligned, stack, widest, with_gap};
use super::{Painter, cased};
use crate::paragraph::{Line, Span, TextAlign, lines};
use crate::scene::Mark;
use crate::spot::Part;
use crate::templates::{Contacts, MUTED, Type};
use crate::view::{Align, Contact, HeaderView};

const ICON: f32 = 14.0;
const ICON_ROOM: f32 = ICON + 8.0;
const PHOTO_GAP: f32 = 16.0;

fn photo_mark(header: &HeaderView, photo: &str, x: f32, y: f32) -> Mark {
    Mark::Photo {
        x,
        y,
        size: header.photo_size,
        radius: header.photo_size * header.photo_radius / 100.0,
        data_url: photo.into(),
    }
}

/// The offset that puts `inner` in the middle of `outer`.
fn middle(inner: f32, outer: f32) -> f32 {
    (outer - inner) / 2.0
}

impl Painter<'_> {
    fn name_lines(&self, text: &str, (kind, part): (Type, Part), width: f32) -> Vec<Line> {
        let mut style = self.style(kind, self.page.name_scale);
        if kind == self.look.full_name {
            style.color = self.page.ink.name.unwrap_or(style.color);
        }
        let spans = [Span {
            text: cased(text, kind),
            style,
            from: self.whole(part, usize::MAX, text, Some(kind)),
        }];
        lines(&spans, width, self.line_height)
    }

    fn contact_span(&self, contact: &Contact, at: usize) -> Span {
        let style = self.style(self.look.contact, self.page.body_scale);
        Span {
            text: contact.value.clone(),
            style: self.linked(style, contact.href.as_deref()),
            from: self.whole(Part::Contact, at, &contact.value, None),
        }
    }

    /// Contacts as one text with a separator between them.
    fn contact_text(
        &self,
        contacts: &[Contact],
        (separator, whole): (&str, bool),
        width: f32,
    ) -> Vec<Line> {
        let style = self.style(self.look.contact, self.page.body_scale);
        let mut done = Vec::new();
        let mut spans: Vec<Span> = Vec::new();
        for (at, contact) in contacts.iter().enumerate() {
            let next = self.contact_span(contact, at);
            if !spans.is_empty() {
                spans.push(Span {
                    text: separator.into(),
                    style: style.clone(),
                    from: Vec::new(),
                });
                let with: Vec<_> = spans.iter().chain([&next]).cloned().collect();
                let all = lines(&with, f32::INFINITY, self.line_height);
                if whole && widest(&all) > width {
                    done.extend(lines(&spans, width, self.line_height));
                    spans.clear();
                }
            }
            spans.push(next);
        }
        done.extend(lines(&spans, width, self.line_height));
        done
    }

    /// One contact with its icon, and its width.
    fn contact_item(
        &self,
        (at, contact): (usize, &Contact),
        icon: Option<bool>,
        room: f32,
    ) -> (Row, f32) {
        let icon_room = if icon.is_some() { ICON_ROOM } else { 0.0 };
        let at_end = icon == Some(true);
        let lines = lines(
            &[self.contact_span(contact, at)],
            room - icon_room,
            self.line_height,
        );
        let text_width = widest(&lines);
        let align = if at_end {
            TextAlign::Right
        } else {
            TextAlign::Left
        };
        let text = stack(aligned(lines, align, text_width));
        let width = text_width + icon_room;
        let mut row = Row {
            height: text.height.max(if icon.is_some() { ICON } else { 0.0 }),
            ..Row::default()
        };
        if icon.is_some() {
            row.scene.marks.push(Mark::Icon {
                name: contact.icon,
                x: if at_end { width - ICON } else { 0.0 },
                y: middle(ICON, row.height),
                size: ICON,
                color: if at_end {
                    self.look.contact.color
                } else {
                    MUTED
                },
            });
        }
        let x = if at_end { 0.0 } else { icon_room };
        row.scene
            .place(text.scene, x, middle(text.height, row.height));
        (row, width)
    }

    /// Contacts one under the other, and the width of the widest.
    fn contact_column(&self, header: &HeaderView, gap: f32, at_end: bool) -> (Row, f32) {
        let icon = header.show_icons.then_some(at_end);
        let items: Vec<_> = header
            .contacts
            .iter()
            .enumerate()
            .map(|contact| self.contact_item(contact, icon, self.width))
            .collect();
        let width = items.iter().map(|item| item.1).fold(0.0, f32::max);
        let rows = items.into_iter().enumerate().map(|(index, (item, own))| {
            let mut row = Row {
                gap: if index == 0 { 0.0 } else { gap },
                height: item.height,
                ..Row::default()
            };
            let x = if at_end { width - own } else { 0.0 };
            row.scene.place(item.scene, x, 0.0);
            row
        });
        (stack(rows.collect()), width)
    }

    /// Contacts in a row that wraps.
    fn contact_row(
        &self,
        header: &HeaderView,
        gap: (f32, f32),
        icons: bool,
        room: f32,
    ) -> Vec<Row> {
        let icon = (icons && header.show_icons).then_some(false);
        let mut rows: Vec<Vec<(Row, f32)>> = Vec::new();
        let mut used = 0.0;
        for contact in header.contacts.iter().enumerate() {
            let item = self.contact_item(contact, icon, room);
            match rows.last_mut() {
                Some(row) if used + gap.0 + item.1 <= room + 0.01 => {
                    used += gap.0 + item.1;
                    row.push(item);
                }
                _ => {
                    used = item.1;
                    rows.push(vec![item]);
                }
            }
        }
        rows.into_iter()
            .enumerate()
            .map(|(index, items)| {
                let gaps = gap.0 * (items.len() - 1) as f32;
                let width = gaps + items.iter().map(|item| item.1).sum::<f32>();
                let height = items.iter().map(|item| item.0.height).fold(0.0, f32::max);
                let mut row = Row {
                    gap: if index == 0 { 0.0 } else { gap.1 },
                    height,
                    ..Row::default()
                };
                let mut x = if self.look.centered {
                    middle(width, room)
                } else {
                    0.0
                };
                for (item, width) in items {
                    row.scene.place(item.scene, x, 0.0);
                    x += width + gap.0;
                }
                row
            })
            .collect()
    }

    /// The name, the headline, and the contacts that stand under them.
    fn texts(&self, header: &HeaderView, room: f32) -> (Vec<Row>, f32) {
        let look = self.look;
        let align = if look.centered {
            TextAlign::Center
        } else {
            TextAlign::Left
        };
        let name = self.name_lines(&header.name, (look.full_name, Part::Name), room);
        let headline = self.name_lines(&header.headline, (look.headline, Part::Headline), room);
        let width = widest(&name).max(widest(&headline));
        let mut rows = aligned(name, align, room);
        rows.extend(with_gap(aligned(headline, align, room), look.headline_gap));
        let contacts = match look.contacts {
            Contacts::Side { .. } => Vec::new(),
            Contacts::Text { separator, whole } => aligned(
                self.contact_text(&header.contacts, (separator, whole), room),
                align,
                room,
            ),
            Contacts::Row { gap, icons } => self.contact_row(header, gap, icons, room),
        };
        rows.extend(with_gap(contacts, look.contacts_gap));
        (rows, width)
    }

    /// The photo with the texts beside it, and the width that they take.
    fn beside_photo(&self, header: &HeaderView) -> (Row, f32) {
        let Some(photo) = &header.photo else {
            let (rows, width) = self.texts(header, self.width);
            return (stack(rows), width);
        };
        let indent = header.photo_size + PHOTO_GAP;
        let (rows, width) = self.texts(header, self.width - indent);
        let texts = stack(rows);
        let mut row = Row {
            height: texts.height.max(header.photo_size),
            ..Row::default()
        };
        let room = row.height - header.photo_size;
        let y = match header.photo_align {
            Align::Top => 0.0,
            Align::Center => room / 2.0,
            Align::Bottom => room,
        };
        row.scene.marks.push(photo_mark(header, photo, 0.0, y));
        row.scene.place(texts.scene, indent, 0.0);
        (row, indent + width)
    }

    fn centered_header(&self, header: &HeaderView) -> Vec<Row> {
        let mut rows = Vec::new();
        if let Some(photo) = &header.photo {
            let size = header.photo_size;
            let mut row = Row {
                height: size + 8.0,
                ..Row::default()
            };
            let mark = photo_mark(header, photo, middle(size, self.width), 0.0);
            row.scene.marks.push(mark);
            rows.push(row);
        }
        rows.extend(self.texts(header, self.width).0);
        rows
    }

    /// The name at the left and the contacts at the right, or under it when a
    /// long name leaves them no room.
    fn split_header(&self, header: &HeaderView, contact_gap: f32, at_end: bool) -> Vec<Row> {
        let gap = if at_end { 24.0 } else { 16.0 };
        let (contacts, contacts_width) = self.contact_column(header, contact_gap, at_end);
        let (identity, identity_width) = self.beside_photo(header);
        if identity_width + gap + contacts_width > self.width {
            return vec![
                identity,
                Row {
                    gap: if contacts.height > 0.0 { gap } else { 0.0 },
                    ..contacts
                },
            ];
        }
        let mut row = Row {
            height: identity.height.max(contacts.height),
            ..Row::default()
        };
        row.scene.place(identity.scene, 0.0, 0.0);
        let x = self.width - contacts_width;
        row.scene.place(contacts.scene, x, 0.0);
        vec![row]
    }

    pub(super) fn header(&self, header: &HeaderView) -> Vec<Row> {
        if self.look.centered {
            return self.centered_header(header);
        }
        if let Contacts::Side { gap, icon_at_end } = self.look.contacts {
            return self.split_header(header, gap, icon_at_end);
        }
        self.barred(self.look.header_bar, |this| {
            vec![this.beside_photo(header).0]
        })
    }
}
