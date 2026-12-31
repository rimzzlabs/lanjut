//! The names in the menu bar of macOS. They are the ones that macOS itself
//! shows in each language, so a few differ from the words inside the app.

use crate::word::Word::{self, Ours};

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

pub const SAVE: Word = Ours([
    "Save",
    "Simpan",
    "Enregistrer",
    "Guardar",
    "Sichern",
    "Salvar",
    "存储",
]);
pub const CLOSE_TAB: Word = Ours([
    "Close Tab",
    "Tutup Tab",
    "Fermer l’onglet",
    "Cerrar pestaña",
    "Tab schließen",
    "Fechar Aba",
    "关闭标签页",
]);
pub const EDIT: Word = Ours([
    "Edit",
    "Edit",
    "Édition",
    "Edición",
    "Bearbeiten",
    "Editar",
    "编辑",
]);
pub const UNDO: Word = Ours([
    "Undo",
    "Urung",
    "Annuler",
    "Deshacer",
    "Widerrufen",
    "Desfazer",
    "撤销",
]);
pub const REDO: Word = Ours([
    "Redo",
    "Ulang",
    "Rétablir",
    "Rehacer",
    "Wiederholen",
    "Refazer",
    "重做",
]);
pub const COPY: Word = Ours([
    "Copy", "Salin", "Copier", "Copiar", "Kopieren", "Copiar", "拷贝",
]);
pub const SELECT_ALL: Word = Ours([
    "Select All",
    "Pilih Semua",
    "Tout sélectionner",
    "Seleccionar todo",
    "Alles auswählen",
    "Selecionar Tudo",
    "全选",
]);
