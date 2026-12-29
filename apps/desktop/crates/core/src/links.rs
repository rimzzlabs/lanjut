//! Header links and link targets. It mirrors `packages/resume/src/link.ts`,
//! `header-links.ts`, and `contact-labels.ts`.

use serde_json::{Map, Value, json};

use crate::model::{Header, new_id};
use crate::text::{js_len, js_trim};

pub const MAX_LINKS: usize = 5;
pub const EMAIL_LABEL: &str = "email";
pub const LABEL_MAX: usize = 40;
/// The fixed link fields from before the list, oldest first.
pub const LEGACY_KEYS: [&str; 3] = ["website", "linkedin", "link"];

pub struct Platform {
    pub id: &'static str,
    pub label: &'static str,
    /// The start of a profile address, before the person's handle.
    pub prefix: Option<&'static str>,
    hosts: &'static [&'static str],
}

const fn platform(
    id: &'static str,
    label: &'static str,
    prefix: &'static str,
    hosts: &'static [&'static str],
) -> Platform {
    Platform {
        id,
        label,
        prefix: if prefix.is_empty() {
            None
        } else {
            Some(prefix)
        },
        hosts,
    }
}

pub const PLATFORMS: [Platform; 23] = [
    platform(
        "linkedin",
        "LinkedIn",
        "linkedin.com/in/",
        &["linkedin.com"],
    ),
    platform("website", "Website", "", &[]),
    platform("github", "GitHub", "github.com/", &["github.com"]),
    platform("gitlab", "GitLab", "gitlab.com/", &["gitlab.com"]),
    platform(
        "stackoverflow",
        "Stack Overflow",
        "stackoverflow.com/users/",
        &["stackoverflow.com"],
    ),
    platform("kaggle", "Kaggle", "kaggle.com/", &["kaggle.com"]),
    platform(
        "huggingface",
        "Hugging Face",
        "huggingface.co/",
        &["huggingface.co"],
    ),
    platform("behance", "Behance", "behance.net/", &["behance.net"]),
    platform("dribbble", "Dribbble", "dribbble.com/", &["dribbble.com"]),
    platform(
        "artstation",
        "ArtStation",
        "artstation.com/",
        &["artstation.com"],
    ),
    platform("figma", "Figma", "figma.com/@", &["figma.com"]),
    platform("vimeo", "Vimeo", "vimeo.com/", &["vimeo.com"]),
    platform(
        "soundcloud",
        "SoundCloud",
        "soundcloud.com/",
        &["soundcloud.com"],
    ),
    platform("medium", "Medium", "medium.com/@", &["medium.com"]),
    platform("substack", "Substack", "", &["substack.com"]),
    platform(
        "youtube",
        "YouTube",
        "youtube.com/@",
        &["youtube.com", "youtu.be"],
    ),
    platform(
        "instagram",
        "Instagram",
        "instagram.com/",
        &["instagram.com"],
    ),
    platform("tiktok", "TikTok", "tiktok.com/@", &["tiktok.com"]),
    platform("x", "X", "x.com/", &["x.com", "twitter.com"]),
    platform(
        "scholar",
        "Google Scholar",
        "scholar.google.com/citations?user=",
        &["scholar.google.com"],
    ),
    platform("orcid", "ORCID", "orcid.org/", &["orcid.org"]),
    platform(
        "researchgate",
        "ResearchGate",
        "researchgate.net/profile/",
        &["researchgate.net"],
    ),
    platform("other", "Link", "", &[]),
];

pub fn platform_of(id: &str) -> Option<&'static Platform> {
    PLATFORMS.iter().find(|platform| platform.id == id)
}

fn scheme_length(text: &str) -> Option<usize> {
    let colon = text.find(':')?;
    let scheme = &text[..colon];
    let valid = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'));
    valid.then_some(colon)
}

/// A link target that is safe to open: http, https, mailto, or tel. A bare
/// address gets https, and any other scheme gives nothing.
pub fn safe_href(raw: &str) -> Option<String> {
    let href = js_trim(raw);
    if href.is_empty() {
        return None;
    }
    let lower = href.to_ascii_lowercase();
    if ["https://", "http://", "mailto:", "tel:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
    {
        return Some(href.into());
    }
    if scheme_length(href).is_some() {
        return None;
    }
    Some(format!("https://{href}"))
}

/// A stored address with its scheme, as the résumé prints it.
pub fn with_https(value: &str) -> String {
    let lower = value.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return value.into();
    }
    format!("https://{value}")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub id: String,
    pub platform: &'static str,
    pub url: String,
}

fn read_link(value: &Value) -> Option<Link> {
    let text = |key: &str| value.get(key)?.as_str();
    Some(Link {
        id: text("id")?.into(),
        platform: platform_of(text("platform")?)?.id,
        url: text("url")?.into(),
    })
}

pub fn new_link(platform: &str, url: &str) -> Value {
    json!({ "id": new_id(), "platform": platform, "url": url })
}

/// Every link of a known shape, an empty address included, for the editor.
pub fn editable_links(header: &Header) -> Vec<Link> {
    header
        .links
        .iter()
        .flatten()
        .filter_map(read_link)
        .collect()
}

/// The links that print: the ones with an address, five at most.
pub fn printed_links(header: &Header) -> Vec<Link> {
    let mut links = editable_links(header);
    links.retain(|link| !js_trim(&link.url).is_empty());
    links.truncate(MAX_LINKS);
    links
}

fn without_scheme(url: &str) -> &str {
    let bare = js_trim(url);
    let bare = match bare.find("://") {
        Some(at) if scheme_length(bare) == Some(at) => &bare[at + 3..],
        _ => bare,
    };
    match bare.get(..4) {
        Some(start) if start.eq_ignore_ascii_case("www.") => &bare[4..],
        _ => bare,
    }
}

fn prefix_of(platform: &str) -> Option<&'static str> {
    platform_of(platform)?.prefix
}

fn after_prefix<'a>(bare: &'a str, prefix: &str) -> Option<&'a str> {
    let start = bare.get(..prefix.len())?;
    start
        .eq_ignore_ascii_case(prefix)
        .then(|| &bare[prefix.len()..])
}

/// The part of an address after the platform's start, or all of it.
pub fn handle<'a>(platform: &str, url: &'a str) -> &'a str {
    let bare = without_scheme(url);
    prefix_of(platform)
        .and_then(|prefix| after_prefix(bare, prefix))
        .unwrap_or(bare)
}

/// Whether a text is an address, and not a bare handle such as `jane`.
pub fn is_address(text: &str) -> bool {
    let text = js_trim(text);
    if text
        .find("://")
        .is_some_and(|at| scheme_length(text) == Some(at))
    {
        return true;
    }
    let host = without_scheme(text).split('/').next().unwrap_or("");
    let word = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    };
    host.contains('.') && host.split('.').all(word)
}

/// Whether an address does not begin with the start of its platform.
pub fn is_off_prefix(platform: &str, url: &str) -> bool {
    prefix_of(platform).is_some_and(|prefix| {
        is_address(url) && after_prefix(without_scheme(url), prefix).is_none()
    })
}

/// The address to store for what a person typed after the platform's start.
pub fn from_handle(platform: &str, typed: &str) -> String {
    let Some(prefix) = prefix_of(platform) else {
        return typed.into();
    };
    let handle = handle(platform, typed);
    if js_trim(handle).is_empty() {
        return String::new();
    }
    format!("{prefix}{handle}")
}

/// The address of a link that moves to another platform. A value that means
/// nothing there is cleared.
pub fn switched(link: &Link, platform: &str) -> String {
    let url = js_trim(&link.url);
    if url.is_empty() {
        return String::new();
    }
    let from_start = prefix_of(link.platform).is_some();
    if prefix_of(platform).is_none() {
        let keep = !from_start && is_address(url);
        return if keep {
            link.url.clone()
        } else {
            String::new()
        };
    }
    if from_start && !is_off_prefix(link.platform, url) {
        return from_handle(platform, handle(link.platform, url));
    }
    if is_off_prefix(platform, url) {
        String::new()
    } else {
        from_handle(platform, url)
    }
}

/// The platform and the address of a link after a person typed in its field.
pub fn typed(link: &Link, text: &str) -> (&'static str, String) {
    let follows = matches!(link.platform, "website" | "other") || is_address(text);
    let platform = if follows {
        detect_platform(text, link.platform)
    } else {
        link.platform
    };
    let whole = prefix_of(platform).is_none()
        || is_off_prefix(link.platform, &link.url)
        || is_off_prefix(platform, text);
    let url = if whole {
        text.into()
    } else {
        from_handle(platform, text)
    };
    (platform, url)
}

/// Whether a filled link cannot be an address.
pub fn is_unusable(link: &Link) -> bool {
    let url = js_trim(&link.url);
    !url.is_empty() && prefix_of(link.platform).is_none() && !is_address(url)
}

/// The platform that the host of an address names, or the fallback.
pub fn detect_platform(url: &str, fallback: &'static str) -> &'static str {
    let lower = js_trim(url).to_lowercase();
    let bare = match lower.find("://") {
        Some(at) if scheme_length(&lower) == Some(at) => &lower[at + 3..],
        _ => lower.as_str(),
    };
    let bare = bare.strip_prefix("www.").unwrap_or(bare);
    let host = bare.split('/').next().unwrap_or("");
    if host.is_empty() {
        return fallback;
    }
    PLATFORMS
        .iter()
        .find(|platform| {
            platform.hosts.iter().any(|known| {
                host == *known
                    || host
                        .strip_suffix(known)
                        .is_some_and(|start| start.ends_with('.'))
            })
        })
        .map_or(fallback, |platform| platform.id)
}

/// Moves the old Website, LinkedIn, and Link fields into the list. Gives the
/// id of the link that each old field became.
pub fn move_legacy_links(header: &mut Header) -> Vec<(&'static str, String)> {
    if !LEGACY_KEYS
        .iter()
        .any(|key| header.fields.0.contains_key(*key))
    {
        return Vec::new();
    }
    let mut links: Vec<Value> = printed_links(header)
        .into_iter()
        .map(|link| json!({ "id": link.id, "platform": link.platform, "url": link.url }))
        .collect();
    let mut ids = Vec::new();
    for key in LEGACY_KEYS {
        let url = js_trim(header.fields.plain(key)).to_owned();
        header.fields.0.shift_remove(key);
        if url.is_empty() {
            continue;
        }
        let fallback = if key == "link" { "other" } else { key };
        let link = new_link(detect_platform(&url, fallback), &url);
        ids.push((key, link["id"].as_str().unwrap_or("").to_owned()));
        links.push(link);
    }
    links.truncate(MAX_LINKS);
    header.links = Some(links);
    ids
}

/// The usable labels: text of a fair length, for the email or for a link that
/// the header still has. Each is keyed by `email` or by the link's id.
pub fn usable_labels(labels: Option<&Value>, header: &Header) -> Map<String, Value> {
    let Some(labels) = labels.and_then(Value::as_object) else {
        return Map::new();
    };
    std::iter::once(EMAIL_LABEL.to_owned())
        .chain(printed_links(header).into_iter().map(|link| link.id))
        .filter_map(|key| {
            let label = labels.get(&key)?.as_str()?;
            let usable = !js_trim(label).is_empty() && js_len(label) <= LABEL_MAX;
            usable.then(|| (key, js_trim(label).into()))
        })
        .collect()
}
