//! Cover letters have no screen yet, but they are the person's work: a restore
//! brings them, the delete of their résumé names them, the undo gives them
//! back, and an export holds them.

use lanjut_core::backup::{ProfileBackup, parse_backup};
use lanjut_core::backup_write::to_backup;
use lanjut_core::model::now_iso;

use super::*;

const FILE: &str = include_str!("../../../core/tests/fixtures/backup-v4.json");
/// The résumé of the file that has a letter.
const RESUME: &str = "hard";

impl Smoke {
    /// How many letters of the résumé are on the disk, if it is there.
    fn letters_on_disk(&self) -> Check<Option<usize>> {
        let store = Store::open(&self.folder).map_err(text)?;
        let library = store.load().map_err(text)?;
        let has = library.resumes.iter().any(|resume| resume.id == RESUME);
        Ok(has.then(|| library.letters_of(RESUME).len()))
    }

    fn has_letters(&self, want: Option<usize>, after: &str) -> Check {
        let found = self.letters_on_disk()?;
        ensure(
            found == want,
            &format!("after {after} the disk has {found:?} letters, not {want:?}"),
        )
    }

    pub(super) async fn letters(&self, cx: &mut AsyncApp) -> Check {
        let ask = self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| library.import_text(FILE, window, cx))
        })?;
        ensure(ask.is_some(), "the backup of version 4 was refused")?;
        self.draw("letters-restore", cx).await?;
        self.click(881.0, 431.0, cx).await?;
        self.draw("letters-library", cx).await?;
        self.has_letters(Some(1), "the restore")?;
        // The menu of the first card, its last row, and the red button.
        self.click(517.0, 552.0, cx).await?;
        self.click(462.0, 697.0, cx).await?;
        self.draw("letters-delete", cx).await?;
        self.click(918.0, 318.0, cx).await?;
        self.draw("letters-undo", cx).await?;
        self.has_letters(None, "the delete")?;
        // The button of the note at the top.
        self.click(1376.0, 847.0, cx).await?;
        self.draw("letters-back", cx).await?;
        self.has_letters(Some(1), "the undo")?;
        let file = self.update(cx, |workspace, _, cx| {
            let library = workspace.read(cx).library.read(cx).library();
            let profiles = library.profiles.iter();
            let backups: Vec<_> = profiles.map(|item| library.backup_of(item)).collect();
            to_backup(&backups, &now_iso())
        })?;
        let first = parse_backup(FILE).map_err(|_| "the fixture does not read")?;
        let again = parse_backup(&file).map_err(|_| "the export does not read")?;
        let letters = |backups: &[ProfileBackup]| -> Vec<_> {
            let letters = backups.iter().flat_map(|backup| backup.letters.clone());
            letters.collect()
        };
        ensure(
            letters(&first).len() == 1 && letters(&first) == letters(&again),
            "the export does not hold the letter that came in",
        )
    }
}
