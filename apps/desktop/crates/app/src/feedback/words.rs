//! What only this app says about a report. The other words are the web's
//! (`lanjut_core::feedback::words`).

use std::time::Duration;

use lanjut_core::feedback::Outcome;

pub const SENT_HERE: &str = "What this app sends";
pub const RELAY: &str = "Send posts this report to lanjut.org: the text above, your name if you enter one, and the technical details if they are on. Lanjut then files it as a public issue on GitHub. The app sends nothing else, and nothing before you press Send.";
pub const RELAY_NO_DETAILS: &str = "With the technical details off, the report says \"Not shared\" for the version and the system.";
pub const GITHUB: &str = "The app sends nothing itself. Your browser opens GitHub with the report in the address, and it becomes public only when you post it there.";

pub const SENDING: &str = "Sending";
pub const COPY: &str = "Copy the report";
pub const COPIED: &str = "Report copied";
pub const ISSUES: &str = "See the issues on GitHub";
pub const CUT: &str = "The report is too long for the address, so GitHub opens with its start only. Copy the report and paste it over the text there.";

const KEPT: &str = "Your text is still here.";

/// Why a report did not go out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    Answer(Outcome),
    TooLarge,
    /// This start of the app has no address for reports.
    NoAddress,
}

/// What the person can do beside Send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Post the report on GitHub themselves.
    Post,
    /// Look whether it is there already.
    Look,
}

fn wait(time: Option<Duration>) -> String {
    let Some(time) = time else {
        return "in a while".into();
    };
    let minutes = time.as_secs().div_ceil(60);
    match minutes {
        0 | 1 => "in a minute".into(),
        2..=90 => format!("in about {minutes} minutes"),
        _ => format!("in about {} hours", minutes.div_ceil(60)),
    }
}

impl Trouble {
    pub fn title(&self) -> &'static str {
        let Self::Answer(outcome) = self else {
            return match self {
                Self::TooLarge => "The report is too long to send",
                _ => "This copy of the app cannot send reports",
            };
        };
        match outcome {
            Outcome::InProgress { .. } => "The report is still on its way",
            Outcome::RateLimited { .. } => "Too many reports from your network",
            Outcome::DailyLimit { .. } => "Lanjut cannot take more reports today",
            Outcome::GithubRefused => "GitHub did not take the report",
            Outcome::Unconfirmed => "The report may be on GitHub already",
            Outcome::Disabled | Outcome::LimiterUnavailable => {
                "Lanjut cannot take reports right now"
            }
            Outcome::Unexpected { status: 404 | 405 } => {
                "Lanjut cannot take reports from this app yet"
            }
            Outcome::NotReached => "The app could not reach lanjut.org",
            Outcome::NoAnswer => "No clear answer came back",
            _ => "It did not send",
        }
    }

    pub fn body(&self) -> String {
        let Self::Answer(outcome) = self else {
            return match self {
                Self::TooLarge => format!("Make it shorter, or post it on GitHub yourself. {KEPT}"),
                _ => format!("You can post it on GitHub yourself. {KEPT}"),
            };
        };
        let what = match outcome {
            Outcome::InProgress { wait: time } => format!(
                "Press Send again {} to get its link. The same report is not filed twice.",
                wait(*time)
            ),
            Outcome::IdReused => "Press Send again.".into(),
            Outcome::RateLimited { wait: time } | Outcome::DailyLimit { wait: time } => format!(
                "Try again {}, or post it on GitHub yourself.",
                wait(*time)
            ),
            Outcome::Unconfirmed => "GitHub did not confirm it, so the app does not send it again. Look for it in the list of issues first.".into(),
            Outcome::Refused { status } => format!(
                "This is a mistake in the app, not in what you wrote (answer {status}). You can post it on GitHub yourself."
            ),
            Outcome::Unexpected { status } if !matches!(status, 404 | 405) => format!(
                "The site gave an answer that the app does not know ({status}). Try again later, or post it on GitHub yourself."
            ),
            Outcome::NotReached => {
                "Check your connection and press Send again, or post it on GitHub yourself.".into()
            }
            Outcome::NoAnswer => {
                "The report may have arrived. Press Send again to make sure: the same report is not filed twice.".into()
            }
            _ => "Try again later, or post it on GitHub yourself.".into(),
        };
        format!("{what} {KEPT}")
    }

    /// Posting by hand is no help where the report may be there already.
    pub fn way(&self) -> Way {
        match self {
            Self::Answer(Outcome::InProgress { .. } | Outcome::Unconfirmed | Outcome::NoAnswer) => {
                Way::Look
            }
            _ => Way::Post,
        }
    }

    pub fn can_send_again(&self) -> bool {
        match self {
            Self::Answer(outcome) => outcome.can_send_again(),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Outcome> {
        let wait = Some(Duration::from_secs(600));
        vec![
            Outcome::InProgress { wait },
            Outcome::IdReused,
            Outcome::RateLimited { wait },
            Outcome::DailyLimit { wait: None },
            Outcome::GithubRefused,
            Outcome::Unconfirmed,
            Outcome::Disabled,
            Outcome::LimiterUnavailable,
            Outcome::Refused { status: 400 },
            Outcome::Unexpected { status: 404 },
            Outcome::Unexpected { status: 405 },
            Outcome::Unexpected { status: 302 },
            Outcome::NotReached,
            Outcome::NoAnswer,
        ]
    }

    #[test]
    fn every_failure_says_that_the_text_is_kept() {
        for outcome in all() {
            let trouble = Trouble::Answer(outcome);
            assert!(trouble.body().ends_with(KEPT), "{trouble:?}");
            assert!(!trouble.title().is_empty());
        }
    }

    #[test]
    fn a_report_that_may_be_filed_leads_to_the_list_of_issues() {
        let way = |outcome| Trouble::Answer(outcome).way();
        assert_eq!(way(Outcome::Unconfirmed), Way::Look);
        assert_eq!(way(Outcome::NoAnswer), Way::Look);
        assert_eq!(way(Outcome::Disabled), Way::Post);
        assert_eq!(way(Outcome::Unexpected { status: 404 }), Way::Post);
        assert!(!Trouble::Answer(Outcome::Unconfirmed).can_send_again());
    }

    #[test]
    fn says_how_long_to_wait() {
        assert_eq!(wait(Some(Duration::from_secs(20))), "in a minute");
        assert_eq!(wait(Some(Duration::from_secs(600))), "in about 10 minutes");
        assert_eq!(wait(Some(Duration::from_secs(7200))), "in about 2 hours");
    }
}
