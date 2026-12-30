//! The heading of a section, with its line.

use super::rows::{Row, aligned, stack, widest};
use super::{Painter, cased};
use crate::paragraph::{Span, TextAlign, lines};
use crate::scene::Mark;
use crate::spot::Part;
use crate::templates::{Heading, Rule};

impl Painter<'_> {
    fn line(&self, rule: Rule, x: f32, y: f32, width: f32) -> Mark {
        let (color, opacity) = self.rule_ink(rule);
        Mark::Rect {
            x,
            y,
            width,
            height: rule.thickness,
            color,
            opacity,
        }
    }

    pub(super) fn heading(&self, title: &str) -> Row {
        let look = self.look;
        let mut style = self.style(look.heading, self.page.title_scale);
        style.color = self.page.ink.heading.unwrap_or(style.color);
        let spans = [Span {
            text: cased(title, look.heading),
            style,
            from: self.whole(Part::Heading, 0, title, Some(look.heading)),
        }];
        let indent = match look.heading_line {
            Heading::Bar(rule) => rule.thickness + rule.gap,
            _ => 0.0,
        };
        let centered = look.heading_centered;
        let lines = lines(&spans, self.width - indent, self.line_height);
        let text_width = widest(&lines);
        let align = if centered {
            TextAlign::Center
        } else {
            TextAlign::Left
        };
        let text = stack(aligned(lines, align, self.width));
        let height = text.height;
        let mut row = Row::default();
        // A line above the text comes first, and the others after it. The
        // order changes nothing that a parser reads.
        match look.heading_line {
            Heading::Plain => {
                row.height = height;
                row.scene.place(text.scene, 0.0, 0.0);
            }
            Heading::Below(rule) | Heading::BelowText(rule) | Heading::BelowShort(rule, _) => {
                row.height = height + rule.gap + rule.thickness;
                row.scene.place(text.scene, 0.0, 0.0);
                let width = match look.heading_line {
                    Heading::BelowText(_) => text_width,
                    Heading::BelowShort(_, width) => width,
                    _ => self.width,
                };
                let x = if centered {
                    (self.width - width) / 2.0
                } else {
                    0.0
                };
                let line = self.line(rule, x, height + rule.gap, width);
                row.scene.marks.push(line);
            }
            Heading::Above(rule) => {
                let top = rule.thickness + rule.gap;
                row.height = top + height;
                row.scene.marks.push(self.line(rule, 0.0, 0.0, self.width));
                row.scene.place(text.scene, 0.0, top);
            }
            Heading::Between(rule) => {
                let top = rule.thickness + rule.gap;
                row.height = height + 2.0 * top;
                row.scene.marks.push(self.line(rule, 0.0, 0.0, self.width));
                row.scene.place(text.scene, 0.0, top);
                let below = self.line(rule, 0.0, top + height + rule.gap, self.width);
                row.scene.marks.push(below);
            }
            Heading::After(rule) | Heading::Around(rule) => {
                row.height = height;
                row.scene.place(text.scene, 0.0, 0.0);
                let y = (height - rule.thickness) / 2.0;
                let end = if centered {
                    (self.width + text_width) / 2.0
                } else {
                    text_width
                };
                let room = self.width - end - rule.gap;
                if room > 0.0 {
                    let after = self.line(rule, end + rule.gap, y, room);
                    row.scene.marks.push(after);
                    if centered {
                        row.scene.marks.push(self.line(rule, 0.0, y, room));
                    }
                }
            }
            Heading::Bar(rule) => {
                row.height = height;
                let (color, opacity) = self.rule_ink(rule);
                row.scene.marks.push(Mark::Rect {
                    x: 0.0,
                    y: 0.0,
                    width: rule.thickness,
                    height,
                    color,
                    opacity,
                });
                row.scene.place(text.scene, indent, 0.0);
            }
            Heading::Dashes(rule, dash, takes_color) => {
                row.height = height + rule.gap + rule.thickness;
                row.scene.place(text.scene, 0.0, 0.0);
                let (color, opacity) = if takes_color {
                    self.rule_ink(rule)
                } else {
                    (rule.color, rule.opacity)
                };
                row.scene.marks.push(Mark::Dashes {
                    x: 0.0,
                    y: height + rule.gap,
                    width: self.width,
                    dash,
                    color,
                    opacity,
                });
            }
        }
        row
    }
}
