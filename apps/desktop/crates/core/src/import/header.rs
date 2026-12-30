//! The name, the contacts, and the links at the top of an extracted résumé.
//! It mirrors `packages/resume/src/import/parse-header.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use super::entry_fields::PLACE_START;
use super::js::{collapse, re, unique_by, word_count, words};
use super::rich_lines::{LinkRules, is_link_line, tokens};
use super::urls::{PdfLink, clean_url, find_urls, is_url_token, url_key};
use crate::links::{MAX_LINKS, detect_platform, new_link};
use crate::model::Header;
use crate::text::js_trim;

static EMAIL: LazyLock<Regex> = LazyLock::new(|| re(r"[\w.+-]+@[\w-]+\.[\w.-]+"));
static LINKEDIN: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)(?:https?://)?(?:www\.)?linkedin\.com/in/[\w%-]+"));
static PHONE: LazyLock<Regex> = LazyLock::new(|| re(r"\+?\d[\d\s().-]{7,}\d"));
static MAIL_SCHEME: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^mailto:"));
static PHONE_SCHEME: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^tel:"));
static CONTACT_SCHEME: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:mailto|tel):"));
static WHOLE_EMAIL: LazyLock<Regex> = LazyLock::new(|| re(r"^[^\s/@]+@[^\s/@]+$"));
static CONTACT_GAP: LazyLock<Regex> = LazyLock::new(|| re(r"\s*[|•·]\s*"));
static CHINESE_NAME: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{Script=Han}{2,4}$"));

pub(super) fn is_contact_line(line: &str) -> bool {
    EMAIL.is_match(line)
        || LINKEDIN.is_match(line)
        || PHONE.is_match(line)
        || !find_urls(line).is_empty()
}

/// A piece of the contacts without its addresses, email, and phone.
fn without_contacts(segment: &str) -> String {
    let text = find_urls(segment)
        .iter()
        .fold(segment.to_owned(), |text, url| {
            text.replace(url.as_str(), " ")
        });
    let text = EMAIL.replace_all(&text, " ");
    let text = PHONE.replace_all(&text, " ");
    js_trim(&collapse(&text)).into()
}

fn looks_like_location(line: &str) -> bool {
    line.contains(',')
        && !line.contains(|c: char| c.is_ascii_digit())
        && PLACE_START.is_match(line)
        && word_count(line) <= 6
        && !is_contact_line(line)
}

/// Family names of two characters. Every other Chinese one is one character.
const DOUBLE_SURNAMES: [&str; 12] = [
    "欧阳", "司马", "上官", "诸葛", "东方", "皇甫", "令狐", "慕容", "尉迟", "长孙", "宇文", "司徒",
];

/// The first and the last name. A Chinese name prints the family name first.
fn read_name(full: &str) -> (String, String) {
    if CHINESE_NAME.is_match(full) {
        let double = DOUBLE_SURNAMES.iter().any(|name| full.starts_with(name));
        let family = if double { 2 } else { 1 };
        let cut = full.char_indices().nth(family);
        let (last, first) = full.split_at(cut.map_or(full.len(), |(at, _)| at));
        return (first.into(), last.into());
    }
    let mut parts = words(full);
    let first = parts.next().unwrap_or("").to_owned();
    (first, parts.collect::<Vec<_>>().join(" "))
}

fn link_target(links: &[PdfLink], scheme: &Regex) -> Option<String> {
    let link = links.iter().find(|link| scheme.is_match(&link.url))?;
    let target = scheme.replace(&link.url, "");
    let target = target.split('?').next().unwrap_or("");
    (!target.is_empty()).then(|| target.into())
}

/// "youtube.com/@channel" is a web address, and an email has no slash.
fn is_web_address(url: &str) -> bool {
    !WHOLE_EMAIL.is_match(url) && !CONTACT_SCHEME.is_match(url)
}

/// The addresses in the top lines in reading order, and then the ones behind
/// a label there. One further down belongs to an entry.
fn header_addresses(preamble: &[String], links: &[&PdfLink]) -> Vec<String> {
    let written = preamble
        .iter()
        .flat_map(|line| tokens(line))
        .filter(|token| is_url_token(token, true))
        .map(clean_url);
    let behind_labels = links.iter().map(|link| link.url.as_str());
    let addresses = written
        .chain(behind_labels)
        .filter(|url| is_web_address(url))
        .map(str::to_owned);
    unique_by(addresses, url_key)
}

/// Rejoins an address that wrapped off a contact line: "… | Jakarta, DKI"
/// over "Jakarta, Indonesia".
fn join_wrapped_address(preamble: &[String], is_contact: impl Fn(&str) -> bool) -> Vec<String> {
    let mut joined: Vec<String> = Vec::new();
    for line in preamble.iter().map(|line| js_trim(line)) {
        let previous = joined.last_mut().filter(|previous| {
            let last = CONTACT_GAP.split(previous).last().unwrap_or("");
            is_contact(previous)
                && !is_contact(line)
                && (previous.ends_with(',') || (line.contains(',') && last.contains(',')))
        });
        match previous {
            Some(previous) => {
                previous.push(' ');
                previous.push_str(line);
            }
            None => joined.push(line.into()),
        }
    }
    joined
}

pub(super) struct HeaderFill {
    pub leftovers: Vec<String>,
    /// The key of every address in the header, so no section repeats one.
    pub urls: HashSet<String>,
}

fn first_match(pattern: &Regex, text: &str) -> Option<String> {
    pattern.find(text).map(|found| found.as_str().into())
}

/// The addresses of the header with the platform of each one. The first one
/// of no known platform is the person's own site.
fn header_links(
    preamble: &[String],
    links: &[&PdfLink],
    linkedin: Option<String>,
) -> Vec<(&'static str, String)> {
    let mut addresses = header_addresses(preamble, links);
    if let Some(linkedin) = linkedin {
        let key = url_key(&linkedin);
        if !addresses.iter().any(|url| url_key(url) == key) {
            addresses.push(linkedin);
        }
    }
    let mut own_site = Some("website");
    addresses
        .into_iter()
        .map(|url| {
            let platform = match detect_platform(&url, "other") {
                "other" => own_site.take().unwrap_or("other"),
                known => known,
            };
            (platform, url)
        })
        .collect()
}

/// Fills the header from the lines above the first heading, and from contacts
/// anywhere. Only the first plausible name and headline count.
pub(super) fn fill_header(
    header: &mut Header,
    preamble: &[String],
    text: &str,
    links: &[PdfLink],
) -> HeaderFill {
    let header_only: Vec<&PdfLink> = links
        .iter()
        .filter(|link| {
            let label = link.label.as_str();
            !label.is_empty() && preamble.iter().any(|line| line.contains(label))
        })
        .collect();
    let labels = header_only.iter().map(|link| js_trim(&link.label).into());
    let rules = LinkRules {
        labels: labels.collect(),
        bare_domains: true,
    };
    let is_contact = |line: &str| is_contact_line(line) || is_link_line(line, &rules);
    let lines = join_wrapped_address(preamble, is_contact);

    let email = first_match(&EMAIL, text).or_else(|| link_target(links, &MAIL_SCHEME));
    let phone = first_match(&PHONE, text).or_else(|| link_target(links, &PHONE_SCHEME));
    let linkedin = first_match(&LINKEDIN, text).or_else(|| {
        let link = links.iter().find(|link| LINKEDIN.is_match(&link.url))?;
        Some(link.url.clone())
    });
    let addresses = header_links(preamble, &header_only, linkedin);
    let kept = addresses.iter().take(MAX_LINKS);
    header.links = Some(
        kept.map(|(platform, url)| new_link(platform, url))
            .collect(),
    );

    let named: Vec<&str> = lines
        .iter()
        .map(|line| js_trim(line))
        .filter(|line| !line.is_empty() && !is_contact(line))
        .collect();
    let name = named.first().copied();
    // A place among the contacts is the place. Otherwise it is the last line
    // like one, because a headline reads like a place too.
    let beside_contacts = lines
        .iter()
        .filter(|line| is_contact(line))
        .flat_map(|line| CONTACT_GAP.split(line))
        .map(without_contacts)
        .find(|segment| looks_like_location(segment));
    let location = beside_contacts.or_else(|| {
        let mut below = named.iter().rev();
        let line = below.find(|line| Some(**line) != name && looks_like_location(line))?;
        Some((*line).into())
    });
    let headline = named.iter().copied().find(|line| {
        Some(*line) != name && Some(*line) != location.as_deref() && word_count(line) <= 8
    });

    let fields = &mut header.fields;
    let mut set = |key: &str, value: Option<&str>| {
        if let Some(value) = value {
            fields.set_plain(key, js_trim(value));
        }
    };
    set("email", email.as_deref());
    set("phone", phone.as_deref());
    if let Some(name) = name {
        let (first, last) = read_name(name);
        set("firstName", Some(&first));
        set("lastName", Some(&last));
    }
    set("jobTitle", headline);
    if let Some(location) = &location {
        let parts: Vec<&str> = location.split(',').map(js_trim).collect();
        set("city", parts.first().copied());
        set("province", Some(parts.get(1).copied().unwrap_or("")));
        set("country", Some(&parts.get(2..).unwrap_or(&[]).join(", ")));
    }

    let used = [name, headline, location.as_deref()];
    let unplaced = lines
        .iter()
        .map(|line| js_trim(line))
        .filter(|line| !line.is_empty() && !used.contains(&Some(*line)) && !is_contact(line));
    // The header holds only so many links. Any more are listed, not dropped.
    let more = addresses
        .iter()
        .skip(MAX_LINKS)
        .map(|(_, url)| url.as_str());
    HeaderFill {
        leftovers: unplaced.chain(more).map(str::to_owned).collect(),
        urls: addresses.iter().map(|(_, url)| url_key(url)).collect(),
    }
}
