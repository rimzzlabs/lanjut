//! The names in the menu bar of macOS. The web app has a few of these words.
//! The others are the ones that macOS itself shows in each language.

use crate::copy::language;
use crate::word::Word::{self, Key, Ours, Own};

pub const SERVICES: Word = Ours([
    "Services",
    "Layanan",
    "Services",
    "Servicios",
    "Dienste",
    "Serviços",
    "服务",
]);
pub const HIDE: Word = Ours([
    "Hide Lanjut",
    "Sembunyikan Lanjut",
    "Masquer Lanjut",
    "Ocultar Lanjut",
    "„Lanjut“ ausblenden",
    "Ocultar Lanjut",
    "隐藏 Lanjut",
]);
pub const HIDE_OTHERS: Word = Ours([
    "Hide Others",
    "Sembunyikan Lainnya",
    "Masquer les autres",
    "Ocultar otros",
    "Andere ausblenden",
    "Ocultar Outros",
    "隐藏其他",
]);
pub const SHOW_ALL: Word = Ours([
    "Show All",
    "Tampilkan Semua",
    "Tout afficher",
    "Mostrar todo",
    "Alle einblenden",
    "Mostrar Tudo",
    "全部显示",
]);
pub const QUIT: Word = Ours([
    "Quit Lanjut",
    "Tutup Lanjut",
    "Quitter Lanjut",
    "Salir de Lanjut",
    "„Lanjut“ beenden",
    "Encerrar Lanjut",
    "退出 Lanjut",
]);
pub const FILE: Word = Ours([
    "File", "File", "Fichier", "Archivo", "Ablage", "Arquivo", "文件",
]);
pub const CLOSE_WINDOW: Word = Ours([
    "Close Window",
    "Tutup Jendela",
    "Fermer la fenêtre",
    "Cerrar ventana",
    "Fenster schließen",
    "Fechar Janela",
    "关闭窗口",
]);
pub const CUT: Word = Ours([
    "Cut",
    "Potong",
    "Couper",
    "Cortar",
    "Ausschneiden",
    "Cortar",
    "剪切",
]);
pub const PASTE: Word = Ours([
    "Paste",
    "Tempel",
    "Coller",
    "Pegar",
    "Einsetzen",
    "Colar",
    "粘贴",
]);
pub const WINDOW: Word = Ours([
    "Window", "Jendela", "Fenêtre", "Ventana", "Fenster", "Janela", "窗口",
]);
pub const MINIMIZE: Word = Ours([
    "Minimize",
    "Minikan",
    "Minimiser",
    "Minimizar",
    "Minimieren",
    "Minimizar",
    "最小化",
]);
pub const ZOOM: Word = Ours([
    "Zoom",
    "Zoom",
    "Réduire/agrandir",
    "Zoom",
    "Zoomen",
    "Zoom",
    "缩放",
]);
pub const FULL: Word = Ours([
    "Enter Full Screen",
    "Masuk ke Layar Penuh",
    "Activer le mode plein écran",
    "Usar pantalla completa",
    "Vollbildmodus",
    "Entrar em Tela Cheia",
    "进入全屏幕",
]);
pub const NOT_FULL: Word = Ours([
    "Exit Full Screen",
    "Keluar dari Layar Penuh",
    "Quitter le mode plein écran",
    "Salir de pantalla completa",
    "Vollbildmodus aus",
    "Sair da Tela Cheia",
    "退出全屏幕",
]);

pub const SAVE: Word = Key("forms.common.save");
pub const EDIT: Word = Key("editor.chrome.edit");
pub const UNDO: Word = Key("editor.chrome.undo");
pub const REDO: Word = Key("editor.chrome.redo");
pub const COPY: Word = Key("editor.leftovers.copy");

/// Apple writes each word of an English name with a capital.
fn named(english: &'static str, word: Word) -> Word {
    if language() == "en" {
        Own(english)
    } else {
        word
    }
}

pub fn close_tab() -> Word {
    named("Close Tab", Key("editor.leave.close.leave"))
}

pub fn select_all() -> Word {
    named("Select All", Key("profile.export.all"))
}
