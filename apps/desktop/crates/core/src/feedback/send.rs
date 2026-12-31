//! The client of `POST /api/feedback/desktop`, by `docs/desktop-feedback.md`.
//! It sends once for each call and never tries again by itself.

use std::io::ErrorKind;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Map, Value, json};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, Error, Timeout};
use url::{Host, Url};

use super::{Detail, Details, Report};

/// How long the app waits. The server gives GitHub 10 seconds, and the contract
/// asks for at least 20.
pub const TIMEOUT: Duration = Duration::from_secs(30);
/// The longest body that the server reads.
const MAX_BODY: usize = 40 * 1024;
pub(super) const MAX_ANSWER: u64 = 64 * 1024;
const LONGEST_WAIT: u64 = 24 * 60 * 60;
/// What the server gets for a detail that it needs and the person left out.
const NOT_SHARED: &str = "Not shared";

/// The report is over the size that the server reads. Only long answers full of
/// emoji or control characters can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooLarge;

/// The address is not one that a report may go to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadEndpoint;

/// A report on its way. A retry sends the same one, so the server can tell that
/// it is the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outgoing {
    id: String,
    content: Map<String, Value>,
}

impl Outgoing {
    /// Makes the report ready when the person presses Send. Give the last one
    /// too: when nothing changed since, its id stays. Without `details`, the
    /// server gets only that they are not shared.
    pub fn prepare(
        last: Option<Self>,
        report: &Report,
        details: Option<&Details>,
    ) -> Result<Self, TooLarge> {
        let mut sent = Map::new();
        for (detail, value) in details.map(Details::rows).unwrap_or_default() {
            // The server names the platform itself, and there is no browser.
            if !matches!(detail, Detail::Platform | Detail::Browser) {
                sent.insert(detail.id().into(), value.into());
            }
        }
        for needed in [Detail::App, Detail::Os] {
            sent.entry(needed.id()).or_insert_with(|| NOT_SHARED.into());
        }
        let mut content = Map::new();
        content.insert("report".into(), report.to_json());
        content.insert("details".into(), sent.into());
        if let Some(last) = last.filter(|last| last.content == content) {
            return Ok(last);
        }
        let outgoing = Self {
            id: new_id(),
            content,
        };
        if outgoing.body().len() > MAX_BODY {
            return Err(TooLarge);
        }
        Ok(outgoing)
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn body(&self) -> String {
        let mut body = self.content.clone();
        body.insert("id".into(), json!(self.id));
        Value::Object(body).to_string()
    }

    /// The same report with a new id, after `Outcome::IdReused`.
    pub fn with_new_id(self) -> Self {
        Self {
            id: new_id(),
            ..self
        }
    }
}

fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// What became of a report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The issue is on GitHub, now or since an earlier try.
    Filed { url: String },
    /// The same report is on its way. Send the same one again after the wait.
    InProgress { wait: Option<Duration> },
    /// Make a new id with `Outgoing::with_new_id`.
    IdReused,
    /// Too many reports from this address.
    RateLimited { wait: Option<Duration> },
    /// Too many reports from everyone today.
    DailyLimit { wait: Option<Duration> },
    /// GitHub refused the report. It is not filed.
    GithubRefused,
    /// The report may be filed. Do not send it again.
    Unconfirmed,
    /// The server takes no reports now.
    Disabled,
    /// The server cannot count reports, so it takes none.
    LimiterUnavailable,
    /// The server found the request wrong. This is a bug in the app.
    Refused { status: u16 },
    /// An answer that is not in the contract, such as 404, or 405 from a site
    /// that has no such endpoint yet.
    Unexpected { status: u16 },
    /// The report did not leave this computer.
    NotReached,
    /// No answer came in time, the connection broke, or the server failed. The report may have
    /// arrived, so a press on Send must send the same one.
    NoAnswer,
}

impl Outcome {
    /// Whether the person can press Send again.
    pub fn can_send_again(&self) -> bool {
        !matches!(
            self,
            Self::Filed { .. } | Self::Unconfirmed | Self::Refused { .. }
        )
    }
}

/// Sends reports to one address.
pub struct Client {
    pub(super) endpoint: String,
    pub(super) agent: Agent,
}

impl Client {
    /// The address must be https. Plain http is for a server on this computer.
    pub fn new(endpoint: &str) -> Result<Self, BadEndpoint> {
        Self::with_timeout(endpoint, TIMEOUT)
    }

    pub fn with_timeout(endpoint: &str, timeout: Duration) -> Result<Self, BadEndpoint> {
        let url = Url::parse(endpoint).map_err(|_| BadEndpoint)?;
        let is_local = match url.host() {
            Some(Host::Ipv4(address)) => address.is_loopback(),
            Some(Host::Ipv6(address)) => address.is_loopback(),
            Some(Host::Domain(name)) => name == "localhost",
            None => return Err(BadEndpoint),
        };
        if url.scheme() != "https" && !(url.scheme() == "http" && is_local) {
            return Err(BadEndpoint);
        }
        #[expect(
            deprecated,
            reason = "ring has no post-quantum keys, and a report becomes a public issue"
        )]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        // The certificates of the system, so a company's own ones work.
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::PlatformVerifier)
            .unversioned_rustls_crypto_provider(provider)
            .build();
        let mut config = Agent::config_builder()
            .tls_config(tls)
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .user_agent("Lanjut");
        if is_local {
            config = config.proxy(None);
        }
        Ok(Self {
            endpoint: url.into(),
            agent: config.build().new_agent(),
        })
    }

    /// Sends a report once and waits for the answer. It blocks, so call it away
    /// from the window's thread.
    pub fn send(&self, outgoing: &Outgoing) -> Outcome {
        let sent = self
            .agent
            .post(&self.endpoint)
            .content_type("application/json")
            .send(outgoing.body());
        let mut response = match sent {
            Ok(response) => response,
            Err(error) => return outcome_of_error(&error),
        };
        let status = response.status().as_u16();
        let wait = response
            .headers()
            .get("retry-after")
            .and_then(|value| value.to_str().ok()?.trim().parse().ok())
            .map(|seconds: u64| Duration::from_secs(seconds.min(LONGEST_WAIT)));
        let body = response.body_mut().with_config().limit(MAX_ANSWER);
        let body = body
            .read_to_vec()
            .ok()
            .and_then(|body| serde_json::from_slice(&body).ok());
        outcome_of(status, &body.unwrap_or_default(), wait)
    }
}

fn outcome_of_error(error: &Error) -> Outcome {
    match error {
        Error::HostNotFound
        | Error::ConnectionFailed
        | Error::Tls(_)
        | Error::Rustls(_)
        | Error::Timeout(Timeout::Resolve | Timeout::Connect) => Outcome::NotReached,
        Error::Io(error)
            if matches!(
                error.kind(),
                ErrorKind::ConnectionRefused
                    | ErrorKind::HostUnreachable
                    | ErrorKind::NetworkUnreachable
                    | ErrorKind::NetworkDown
                    | ErrorKind::AddrNotAvailable
            ) =>
        {
            Outcome::NotReached
        }
        _ => Outcome::NoAnswer,
    }
}

/// The address of an issue, if it is one. The app opens it in the browser, so
/// nothing else may pass.
pub(super) fn issue_url(answer: &Value) -> Option<String> {
    let url = Url::parse(answer.get("url")?.as_str()?).ok()?;
    let is_issue = url.scheme() == "https"
        && url.host_str() == Some("github.com")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none();
    is_issue.then(|| url.into())
}

fn outcome_of(status: u16, answer: &Value, wait: Option<Duration>) -> Outcome {
    let code = answer.get("error").and_then(Value::as_str).unwrap_or("");
    match (status, code) {
        // Without the address of an issue, nobody can say that it is filed.
        (200 | 201, _) => {
            issue_url(answer).map_or(Outcome::Unconfirmed, |url| Outcome::Filed { url })
        }
        (409, "id-reused") => Outcome::IdReused,
        (409, _) => Outcome::InProgress { wait },
        (429, "daily-limit") => Outcome::DailyLimit { wait },
        (429, _) => Outcome::RateLimited { wait },
        (502, "github-error") => Outcome::GithubRefused,
        (502, "github-unconfirmed") => Outcome::Unconfirmed,
        (503, "limiter-unavailable") => Outcome::LimiterUnavailable,
        (503, "feedback-disabled") => Outcome::Disabled,
        // Something between the app and GitHub broke, so it may be filed.
        (500.., _) => Outcome::NoAnswer,
        (405, "method-not-allowed") | (400 | 413 | 415, _) => Outcome::Refused { status },
        _ => Outcome::Unexpected { status },
    }
}
