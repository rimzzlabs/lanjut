//! The patterns in the phone data: a small part of what a regular expression
//! can say, for texts of digits.

use std::ops::Range;

#[derive(Debug)]
enum Node {
    Byte(u8),
    /// `\d` and `[...]`: the digits that fit.
    Digits([bool; 10]),
    /// The branches, and the number of the group when it is kept.
    Group(Vec<Vec<Self>>, Option<usize>),
    Repeat(Box<Self>, usize, usize),
    End,
}

/// Where the kept groups of a match are. The whole match is the first.
pub type Groups = Vec<Option<Range<usize>>>;

#[derive(Debug)]
pub struct Pattern {
    branches: Vec<Vec<Node>>,
    groups: usize,
}

struct Reader<'a> {
    rest: &'a [u8],
    groups: usize,
}

impl Reader<'_> {
    fn next(&mut self) -> Option<u8> {
        let (first, rest) = self.rest.split_first()?;
        self.rest = rest;
        Some(*first)
    }

    fn takes(&mut self, words: &[u8]) -> bool {
        let rest = self.rest.strip_prefix(words);
        if let Some(rest) = rest {
            self.rest = rest;
        }
        rest.is_some()
    }

    fn number(&mut self) -> usize {
        let mut number = 0;
        while let Some(digit) = self.rest.first().filter(|byte| byte.is_ascii_digit()) {
            number = number * 10 + usize::from(digit - b'0');
            self.rest = &self.rest[1..];
        }
        number
    }

    fn set(&mut self) -> [bool; 10] {
        let mut set = [false; 10];
        let mut last = 0;
        while let Some(byte) = self.next().filter(|byte| *byte != b']') {
            let from = if byte == b'-' { last } else { byte };
            let to = if byte == b'-' {
                self.next().unwrap_or(last)
            } else {
                byte
            };
            for digit in from..=to {
                if digit.is_ascii_digit() {
                    set[usize::from(digit - b'0')] = true;
                }
            }
            last = to;
        }
        set
    }

    fn times(&mut self, node: Node) -> Node {
        if self.takes(b"?") {
            return Node::Repeat(Box::new(node), 0, 1);
        }
        if !self.takes(b"{") {
            return node;
        }
        let least = self.number();
        let most = if self.takes(b",") {
            self.number()
        } else {
            least
        };
        self.takes(b"}");
        Node::Repeat(Box::new(node), least, most)
    }

    fn branches(&mut self) -> Vec<Vec<Node>> {
        let mut branches = vec![Vec::new()];
        while let Some(byte) = self.next() {
            let node = match byte {
                b')' => break,
                b'|' => {
                    branches.push(Vec::new());
                    continue;
                }
                b'$' => Node::End,
                b'[' => Node::Digits(self.set()),
                b'\\' if self.takes(b"d") => Node::Digits([true; 10]),
                b'(' => {
                    let kept = (!self.takes(b"?:")).then(|| {
                        self.groups += 1;
                        self.groups
                    });
                    Node::Group(self.branches(), kept)
                }
                byte => Node::Byte(byte),
            };
            let node = self.times(node);
            if let Some(branch) = branches.last_mut() {
                branch.push(node);
            }
        }
        branches
    }
}

/// What comes after a part of the pattern: it says whether the rest fits.
type Next<'a> = &'a mut dyn FnMut(usize, &mut Groups) -> bool;

fn run(nodes: &[Node], text: &[u8], at: usize, groups: &mut Groups, next: Next) -> bool {
    let Some((node, rest)) = nodes.split_first() else {
        return next(at, groups);
    };
    step(node, text, at, groups, &mut |at, groups| {
        run(rest, text, at, groups, next)
    })
}

fn step(node: &Node, text: &[u8], at: usize, groups: &mut Groups, next: Next) -> bool {
    match node {
        Node::Byte(byte) => text.get(at) == Some(byte) && next(at + 1, groups),
        Node::Digits(set) => {
            let digit = text.get(at).filter(|byte| byte.is_ascii_digit());
            digit.is_some_and(|digit| set[usize::from(digit - b'0')]) && next(at + 1, groups)
        }
        Node::End => at == text.len() && next(at, groups),
        Node::Group(branches, kept) => branches.iter().any(|branch| {
            let before = groups.clone();
            let fits = run(branch, text, at, groups, &mut |end, groups| {
                if let Some(kept) = kept {
                    groups[*kept] = Some(at..end);
                }
                next(end, groups)
            });
            if !fits {
                *groups = before;
            }
            fits
        }),
        Node::Repeat(node, least, most) => repeat(node, (*least, *most), text, at, groups, next),
    }
}

/// As many times as fit, then fewer.
fn repeat(
    node: &Node,
    (least, most): (usize, usize),
    text: &[u8],
    at: usize,
    groups: &mut Groups,
    next: Next,
) -> bool {
    let again = (least.saturating_sub(1), most.saturating_sub(1));
    (most > 0
        && step(node, text, at, groups, &mut |end, groups| {
            end > at && repeat(node, again, text, end, groups, next)
        }))
        || (least == 0 && next(at, groups))
}

impl Pattern {
    pub fn new(words: &str) -> Self {
        let mut reader = Reader {
            rest: words.as_bytes(),
            groups: 0,
        };
        Self {
            branches: reader.branches(),
            groups: reader.groups,
        }
    }

    fn at(&self, text: &str, start: usize, whole: bool) -> Option<Groups> {
        let mut groups = vec![None; self.groups + 1];
        let mut end = None;
        let fits = self.branches.iter().any(|branch| {
            run(branch, text.as_bytes(), start, &mut groups, &mut |at, _| {
                let done = !whole || at == text.len();
                if done {
                    end = Some(at);
                }
                done
            })
        });
        groups[0] = end.filter(|_| fits).map(|end| start..end);
        fits.then_some(groups)
    }

    /// Whether the pattern is the whole text.
    pub fn is_all_of(&self, text: &str) -> bool {
        self.at(text, 0, true).is_some()
    }

    /// The match at the start of the text.
    pub fn starts(&self, text: &str) -> Option<Groups> {
        self.at(text, 0, false)
    }

    /// The first match in the text.
    pub fn find(&self, text: &str) -> Option<Groups> {
        (0..=text.len()).find_map(|start| self.at(text, start, false))
    }

    /// The text with its first match written in another way: `$1` is the first
    /// group.
    pub fn replace(&self, text: &str, with: &str) -> String {
        let Some(groups) = self.find(text) else {
            return text.to_owned();
        };
        let place = groups[0].clone().unwrap_or(0..0);
        format!(
            "{}{}{}",
            &text[..place.start],
            fill(with, text, &groups),
            &text[place.end..]
        )
    }
}

pub fn fill(with: &str, text: &str, groups: &Groups) -> String {
    let mut written = String::new();
    let mut letters = with.chars().peekable();
    while let Some(letter) = letters.next() {
        let number = letters.peek().and_then(|next| next.to_digit(10));
        let number = number.map(|number| number as usize);
        match number.filter(|number| letter == '$' && (1..groups.len()).contains(number)) {
            Some(number) => {
                letters.next();
                let group = groups[number].clone();
                written.push_str(group.map_or("", |group| &text[group]));
            }
            None => written.push(letter),
        }
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_fits_as_in_a_browser() {
        let pattern = Pattern::new("(?:1[2-4]|5)\\d{2,3}");
        for (text, whole) in [
            ("1234", true),
            ("512", true),
            ("5123", true),
            ("1512", false),
        ] {
            assert_eq!(pattern.is_all_of(text), whole, "{text}");
        }
        assert!(!pattern.is_all_of("51234"));
        let start = pattern.starts("51234").and_then(|groups| groups[0].clone());
        assert_eq!(start, Some(0..4));
    }

    #[test]
    fn groups_go_into_the_new_text() {
        let pattern = Pattern::new("(\\d{3})(\\d{3,4})(\\d)?");
        assert_eq!(pattern.replace("5551234", "$1 $2-$3"), "555 1234-");
        assert_eq!(pattern.replace("12", "$1"), "12");
    }

    #[test]
    fn a_broken_pattern_does_not_stop_the_app() {
        for words in ["(", ")", "[", "[-", "{", "\\", "a{2", "(?:|)", "(?:)?"] {
            let pattern = Pattern::new(words);
            pattern.is_all_of("123");
            pattern.find("123");
        }
    }
}
