//! The file dialogs of Linux come from another program, the desktop portal. A
//! small system can lack it, and then no dialog opens.

use gpui::AsyncWindowContext;

use crate::files;
use crate::word::Word::{self, Ours};

const REFUSED: Word = Ours([
    "The file dialog did not open",
    "Dialog berkas tidak terbuka",
    "La fenêtre de choix de fichier ne s'est pas ouverte",
    "El diálogo de archivos no se abrió",
    "Der Dateidialog hat sich nicht geöffnet",
    "A janela de arquivos não abriu",
    "文件对话框未能打开",
]);

/// Says why no dialog opened. A person who closes one hears nothing.
pub fn tell_if_refused<T, E: ToString, C>(
    answer: &Result<Result<T, E>, C>,
    cx: &mut AsyncWindowContext,
) {
    if let Ok(Err(error)) = answer {
        let why = error.to_string();
        cx.update(|window, cx| files::failed(REFUSED, why, window, cx))
            .ok();
    }
}
