//! The words of the job tracker.

use lanjut_core::application::Stage;
use lanjut_core::words::fill;

use crate::word::Word::{self, Key, Ours};

pub const NEW: Word = Key("tracker.newApplication");
pub const EMPTY: Word = Key("tracker.emptyTitle");
pub const EMPTY_BODY: Word = Key("tracker.emptyDescription");
pub const ALL: Word = Key("tracker.allStages");
pub const STAGE: Word = Key("tracker.form.stage");
pub const SEARCH: Word = Key("tracker.toolbar.search");
pub const NONE_AT_STAGE: Word = Key("tracker.list.noneAtStage");
pub const OPEN_POSTING: Word = Key("tracker.list.openPosting");
pub const OPEN_PORTAL: Word = Key("tracker.list.openPortal");
pub const NEW_HINT: Word = Key("tracker.form.newDescription");
pub const COMPANY: Word = Key("tracker.form.company");
pub const COMPANY_HERE: Word = Key("tracker.form.companyPlaceholder");
pub const ROLE: Word = Key("tracker.form.role");
pub const ROLE_HERE: Word = Key("tracker.form.rolePlaceholder");
pub const RESUME: Word = Key("tracker.form.resume");
pub const NO_RESUME: Word = Key("tracker.form.resumeNone");
pub const LETTER: Word = Key("tracker.form.letter");
pub const NO_LETTER: Word = Key("tracker.form.letterNone");
pub const LETTER_OPEN: Word = Key("tracker.form.letterOpen");
pub const LETTER_WRITE: Word = Key("tracker.form.letterWrite");
pub const LETTER_NEEDS_RESUME: Word = Key("tracker.form.letterNeedsResume");
pub const POSTING_URL: Word = Key("tracker.form.postingUrl");
pub const POSTING_URL_HERE: Word = Key("tracker.form.postingUrlPlaceholder");
pub const PORTAL_URL: Word = Key("tracker.form.portalUrl");
pub const PORTAL_URL_HERE: Word = Key("tracker.form.portalUrlPlaceholder");
pub const COMPANY_URL: Word = Key("tracker.form.companyUrl");
pub const COMPANY_URL_HERE: Word = Key("tracker.form.companyUrlPlaceholder");
pub const POSTING: Word = Key("tracker.form.postingText");
pub const POSTING_HINT: Word = Key("tracker.form.postingTextHint");
pub const NOTES: Word = Key("tracker.form.notes");
pub const NOTES_HERE: Word = Key("tracker.form.notesPlaceholder");
pub const LINKS: Word = Key("tracker.form.linksSection");
pub const COMPANY_REQUIRED: Word = Key("tracker.form.companyRequired");
pub const ROLE_REQUIRED: Word = Key("tracker.form.roleRequired");
pub const NOT_A_LINK: Word = Key("tracker.form.urlInvalid");
pub const CONFLICT: Word = Key("tracker.form.conflict");
pub const SAVED: Word = Key("tracker.form.autoSaved");
pub const NOT_SAVED: Word = Key("tracker.form.notSaved");
pub const MATCH_BODY: Word = Key("tracker.match.description");
pub const MATCH_NO_RESUME: Word = Key("tracker.match.noResume");
pub const MATCH_NO_POSTING: Word = Key("tracker.match.noPosting");
pub const MATCH_NO_WORDS: Word = Key("tracker.match.noWords");
pub const MATCH_RESUME_GONE: Word = Key("tracker.match.resumeGone");
pub const MATCH_ALL: Word = Key("tracker.match.allFound");
pub const DELETE: Word = Key("platform.grid.delete");
pub const UNDO: Word = Key("forms.common.undo");
pub const LINK_DROPPED: Word = Ours([
    "A link is not a web address, so it was not saved. Everything else was.",
    "Ada tautan yang bukan alamat web, jadi nggak disimpan. Sisanya tersimpan.",
    "Un lien n'est pas une adresse web, il n'a donc pas été enregistré. Tout le reste l'a été.",
    "Un enlace no es una dirección web, así que no se guardó. Todo lo demás sí.",
    "Ein Link ist keine Webadresse und wurde deshalb nicht gespeichert. Alles andere schon.",
    "Um link não é um endereço da web, então não foi salvo. Todo o resto foi.",
    "有一个链接不是网址，所以没有保存。其他内容都已保存。",
]);

pub const fn stage(stage: Stage) -> Word {
    match stage {
        Stage::Saved => Key("tracker.stages.saved"),
        Stage::Applied => Key("tracker.stages.applied"),
        Stage::Interview => Key("tracker.stages.interview"),
        Stage::Offer => Key("tracker.stages.offer"),
        Stage::Rejected => Key("tracker.stages.rejected"),
    }
}

pub const fn meaning(stage: Stage) -> Word {
    match stage {
        Stage::Saved => Key("tracker.stageMeanings.saved"),
        Stage::Applied => Key("tracker.stageMeanings.applied"),
        Stage::Interview => Key("tracker.stageMeanings.interview"),
        Stage::Offer => Key("tracker.stageMeanings.offer"),
        Stage::Rejected => Key("tracker.stageMeanings.rejected"),
    }
}

pub fn no_match(query: &str) -> String {
    fill("tracker.toolbar.noMatch", &[("query", &query)])
}

pub fn deleted(company: &str) -> String {
    fill("tracker.form.deleted", &[("company", &company)])
}

pub fn open_link(label: &str) -> String {
    fill("tracker.form.openLink", &[("label", &label)])
}

pub fn since(stage: &str, date: &str) -> String {
    fill("tracker.list.since", &[("stage", &stage), ("date", &date)])
}

pub fn open(role: &str, company: &str) -> String {
    fill(
        "tracker.list.open",
        &[("role", &role), ("company", &company)],
    )
}

pub fn progress(step: usize, stage: &str) -> String {
    fill(
        "tracker.list.progress",
        &[("step", &step), ("stage", &stage)],
    )
}

pub fn score(score: u8) -> String {
    fill("tracker.match.scoreLabel", &[("score", &score)])
}

pub fn missing(count: usize) -> String {
    fill("tracker.match.missing", &[("count", &count)])
}

pub fn matched(count: usize) -> String {
    fill("tracker.match.matched", &[("count", &count)])
}

pub fn more(count: usize) -> String {
    fill("tracker.match.more", &[("count", &count)])
}

const UNKNOWN: Word = Ours([
    "{count, plural, one {# application has a stage that this version does not know, so the list leaves it out. Nothing is lost on this device, but a new backup does not hold it.} other {# applications have a stage that this version does not know, so the list leaves them out. Nothing is lost on this device, but a new backup does not hold them.}}",
    "{count} lamaran punya tahap yang belum dikenal versi ini, jadi nggak tampil di daftar. Nggak ada yang hilang di perangkat ini, tapi cadangan baru nggak memuatnya.",
    "{count, plural, one {# candidature a une étape que cette version ne connaît pas, donc la liste ne l'affiche pas. Rien n'est perdu sur cet appareil, mais une nouvelle sauvegarde ne la contient pas.} other {# candidatures ont une étape que cette version ne connaît pas, donc la liste ne les affiche pas. Rien n'est perdu sur cet appareil, mais une nouvelle sauvegarde ne les contient pas.}}",
    "{count, plural, one {# candidatura tiene una etapa que esta versión no conoce, así que la lista no la muestra. No se pierde nada en este dispositivo, pero una copia nueva no la incluye.} other {# candidaturas tienen una etapa que esta versión no conoce, así que la lista no las muestra. No se pierde nada en este dispositivo, pero una copia nueva no las incluye.}}",
    "{count, plural, one {# Bewerbung hat eine Phase, die diese Version nicht kennt. Die Liste zeigt sie deshalb nicht. Auf diesem Gerät geht nichts verloren, aber ein neues Backup enthält sie nicht.} other {# Bewerbungen haben eine Phase, die diese Version nicht kennt. Die Liste zeigt sie deshalb nicht. Auf diesem Gerät geht nichts verloren, aber ein neues Backup enthält sie nicht.}}",
    "{count, plural, one {# candidatura tem uma etapa que esta versão não conhece, então a lista não a mostra. Nada se perde neste dispositivo, mas um novo backup não a inclui.} other {# candidaturas têm uma etapa que esta versão não conhece, então a lista não as mostra. Nada se perde neste dispositivo, mas um novo backup não as inclui.}}",
    "有 {count} 条求职投递处于这个版本不认识的阶段，所以列表中没有显示。这台设备上没有丢失任何内容，但新的备份不会包含它们。",
]);

/// Applications whose stage is from a newer version.
pub fn unknown(count: usize) -> String {
    UNKNOWN.fill(&[("count", &count)])
}
