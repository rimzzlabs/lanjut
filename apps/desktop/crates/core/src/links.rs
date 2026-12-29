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
    hosts: &'static [&'static str],
}

const fn platform(
    id: &'static str,
    label: &'static str,
    hosts: &'static [&'static str],
) -> Platform {
    Platform { id, label, hosts }
}

pub const PLATFORMS: [Platform; 23] = [
    platform("linkedin", "LinkedIn", &["linkedin.com"]),
    platform("website", "Website", &[]),
    platform("github", "GitHub", &["github.com"]),
    platform("gitlab", "GitLab", &["gitlab.com"]),
    platform("stackoverflow", "Stack Overflow", &["stackoverflow.com"]),
    platform("kaggle", "Kaggle", &["kaggle.com"]),
    platform("huggingface", "Hugging Face", &["huggingface.co"]),
    platform("behance", "Behance", &["behance.net"]),
    platform("dribbble", "Dribbble", &["dribbble.com"]),
    platform("artstation", "ArtStation", &["artstation.com"]),
    platform("figma", "Figma", &["figma.com"]),
    platform("vimeo", "Vimeo", &["vimeo.com"]),
    platform("soundcloud", "SoundCloud", &["soundcloud.com"]),
    platform("medium", "Medium", &["medium.com"]),
    platform("substack", "Substack", &["substack.com"]),
    platform("youtube", "YouTube", &["youtube.com", "youtu.be"]),
    platform("instagram", "Instagram", &["instagram.com"]),
    platform("tiktok", "TikTok", &["tiktok.com"]),
    platform("x", "X", &["x.com", "twitter.com"]),
    platform("scholar", "Google Scholar", &["scholar.google.com"]),
    platform("orcid", "ORCID", &["orcid.org"]),
    platform("researchgate", "ResearchGate", &["researchgate.net"]),
    platform("other", "Link", &[]),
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
