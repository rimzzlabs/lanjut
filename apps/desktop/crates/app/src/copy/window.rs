//! The buttons of the window, and a start that fails. The web app has no such
//! words.

use crate::word::Word::{self, Key, Ours};

pub const MINIMIZE: Word = Ours([
    "Minimize",
    "Minimalkan",
    "Réduire",
    "Minimizar",
    "Minimieren",
    "Minimizar",
    "最小化",
]);
pub const MAXIMIZE: Word = Ours([
    "Maximize",
    "Maksimalkan",
    "Agrandir",
    "Maximizar",
    "Maximieren",
    "Maximizar",
    "最大化",
]);
pub const RESTORE: Word = Ours([
    "Restore",
    "Pulihkan",
    "Restaurer",
    "Restaurar",
    "Wiederherstellen",
    "Restaurar",
    "还原",
]);
pub const CLOSE: Word = Ours([
    "Close window",
    "Tutup jendela",
    "Fermer la fenêtre",
    "Cerrar la ventana",
    "Fenster schließen",
    "Fechar a janela",
    "关闭窗口",
]);
/// The button in the corner of a dialog.
pub const CLOSE_DIALOG: Word = Key("ui.close");

pub const FAILED: Word = Ours([
    "Lanjut could not start",
    "Lanjut gagal dibuka",
    "Lanjut n'a pas pu démarrer",
    "Lanjut no pudo iniciarse",
    "Lanjut konnte nicht starten",
    "O Lanjut não conseguiu iniciar",
    "Lanjut 无法启动",
]);
pub const FAILED_HINT: Word = Ours([
    "The folder that holds your résumés could not be opened. Your files are as they were.",
    "Folder tempat CV-mu disimpan nggak bisa dibuka. Berkas-berkasmu tetap seperti semula.",
    "Le dossier qui contient vos CV n'a pas pu être ouvert. Vos fichiers sont restés tels quels.",
    "No se pudo abrir la carpeta donde están tus CV. Tus archivos siguen como estaban.",
    "Der Ordner mit deinen Lebensläufen konnte nicht geöffnet werden. Deine Dateien sind unverändert.",
    "Não foi possível abrir a pasta dos seus currículos. Seus arquivos continuam como estavam.",
    "无法打开存放简历的文件夹。你的文件没有任何改动。",
]);
pub const TRY_AGAIN: Word = crate::copy::library::TRY_AGAIN;
pub const CLOSE_APP: Word = Key("ui.close");
