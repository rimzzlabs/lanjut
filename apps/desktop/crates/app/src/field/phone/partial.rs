//! The first digits of a number against a pattern that wants more of them. It
//! follows the web's library step by step, also where that one is odd.

#[derive(Debug)]
enum Tree {
    Byte(u8),
    OneOf(Vec<u8>),
    Any(Vec<Vec<Self>>),
}

enum Fit {
    /// How many letters it took.
    Whole(usize),
    /// The text ended before the pattern.
    Part,
    /// The pattern ended before the text.
    Over,
}

fn one_of(words: &[u8]) -> Vec<u8> {
    let mut set = Vec::new();
    for (at, byte) in words.iter().enumerate() {
        match (at.checked_sub(1).map(|at| words[at]), words.get(at + 1)) {
            (Some(from), Some(to)) if *byte == b'-' => set.extend(from + 1..*to),
            _ => set.push(*byte),
        }
    }
    set
}

fn read(rest: &mut &[u8]) -> Vec<Vec<Tree>> {
    let mut branches = vec![Vec::new()];
    while let Some((byte, after)) = rest.split_first() {
        *rest = after;
        let tree = match byte {
            b')' => break,
            b'|' => {
                branches.push(Vec::new());
                continue;
            }
            b'(' => {
                *rest = rest.strip_prefix(b"?:").unwrap_or(rest);
                Tree::Any(read(rest))
            }
            b'[' => {
                let end = rest.iter().position(|byte| *byte == b']');
                let (set, after) = rest.split_at(end.unwrap_or(rest.len()));
                *rest = after.get(1..).unwrap_or_default();
                Tree::OneOf(one_of(set))
            }
            byte => Tree::Byte(*byte),
        };
        if let Some(branch) = branches.last_mut() {
            branch.push(tree);
        }
    }
    branches
}

fn fit_one(is_it: bool, text: &[u8], last: bool) -> Option<Fit> {
    match text.len() {
        _ if !is_it => None,
        1 => Some(Fit::Whole(1)),
        _ if last => Some(Fit::Over),
        _ => Some(Fit::Whole(1)),
    }
}

fn fit(tree: &Tree, text: &[u8], last: bool) -> Option<Fit> {
    let first = text.first()?;
    match tree {
        Tree::Byte(byte) => fit_one(first == byte, text, last),
        Tree::OneOf(set) => fit_one(set.contains(first), text, last),
        Tree::Any(branches) => {
            let mut part = None;
            for branch in branches {
                match fit_all(branch, text, last) {
                    Some(Fit::Part) => part = Some(Fit::Part),
                    None => {}
                    found => return found,
                }
            }
            part
        }
    }
}

fn fit_all(trees: &[Tree], text: &[u8], last: bool) -> Option<Fit> {
    let mut taken = 0;
    for (at, tree) in trees.iter().enumerate() {
        let is_last = at + 1 == trees.len();
        match fit(tree, &text[taken..], last && is_last)? {
            Fit::Whole(more) => taken += more,
            other => return Some(other),
        }
        if taken == text.len() {
            return Some(if is_last {
                Fit::Whole(taken)
            } else {
                Fit::Part
            });
        }
    }
    Some(if last { Fit::Over } else { Fit::Whole(taken) })
}

/// Whether a number that starts with these digits can still fit the pattern.
pub fn can_start(pattern: &str, digits: &str) -> bool {
    let tree = Tree::Any(read(&mut pattern.as_bytes()));
    fit(&tree, digits.as_bytes(), true).is_some()
}
