//! The words of the note about the older Lanjut. Its interface has English,
//! Indonesian, and French only (tag v1.8.2), so the other languages name its
//! page and its buttons in English.

use crate::word::Word::{self, Key, Ours};

/// The start brought the résumés of the version before this one.
pub const CAME: Word = Ours([
    "{count, plural, one {# résumé} other {# résumés}} from your previous version of Lanjut came over.",
    "{count} CV dari versi Lanjut sebelumnya sudah ada di sini.",
    "{count, plural, one {# CV de votre version précédente de Lanjut est maintenant ici.} other {# CV de votre version précédente de Lanjut sont maintenant ici.}}",
    "{count, plural, one {# CV de tu versión anterior de Lanjut ya está aquí.} other {# CV de tu versión anterior de Lanjut ya están aquí.}}",
    "{count, plural, one {# Lebenslauf aus deiner vorherigen Lanjut-Version ist jetzt hier.} other {# Lebensläufe aus deiner vorherigen Lanjut-Version sind jetzt hier.}}",
    "{count, plural, one {# currículo da sua versão anterior do Lanjut já está aqui.} other {# currículos da sua versão anterior do Lanjut já estão aqui.}}",
    "上一版 Lanjut 中的 {count} 份简历已经在这里了。",
]);

pub const OPEN: Word = Ours([
    "The previous Lanjut is still open. Close it, then start Lanjut again. Your last changes come over then.",
    "Lanjut versi sebelumnya masih terbuka. Tutup dulu, lalu buka Lanjut lagi. Perubahan terakhirmu akan ikut pindah.",
    "La version précédente de Lanjut est encore ouverte. Fermez-la, puis relancez Lanjut. Vos dernières modifications arriveront alors.",
    "La versión anterior de Lanjut sigue abierta. Ciérrala y vuelve a abrir Lanjut. Tus últimos cambios llegarán entonces.",
    "Die vorherige Lanjut-Version ist noch offen. Schließe sie und starte Lanjut neu. Dann kommen auch deine letzten Änderungen.",
    "A versão anterior do Lanjut ainda está aberta. Feche-a e abra o Lanjut de novo. Suas últimas alterações virão então.",
    "上一版 Lanjut 还开着。请关闭它，再重新启动 Lanjut，最后的修改就会转移过来。",
]);

pub const MISSED: Word = Ours([
    "Some documents from your previous version of Lanjut could not come over. They are still on this computer, and Lanjut did not change them.",
    "Beberapa dokumen dari versi Lanjut sebelumnya belum bisa dipindahkan. Semuanya masih ada di komputer ini, dan Lanjut nggak mengubahnya.",
    "Certains documents de votre version précédente de Lanjut n'ont pas pu être repris. Ils sont toujours sur cet ordinateur, et Lanjut ne les a pas modifiés.",
    "No se pudieron traer algunos documentos de tu versión anterior de Lanjut. Siguen en este dispositivo, y Lanjut no los cambió.",
    "Einige Dokumente aus deiner vorherigen Lanjut-Version konnten nicht übernommen werden. Sie sind noch auf diesem Computer, und Lanjut hat sie nicht verändert.",
    "Alguns documentos da sua versão anterior do Lanjut não puderam ser trazidos. Eles ainda estão neste computador, e o Lanjut não os alterou.",
    "上一版 Lanjut 中的部分文档未能转移。它们仍在这台电脑上，Lanjut 没有改动它们。",
]);

/// The note shows when nothing could be read, so it cannot say that a résumé is
/// there.
pub const TITLE: Word = Ours([
    "Résumés from the older Lanjut can still be on this computer",
    "CV dari Lanjut versi lama mungkin masih ada di komputer ini",
    "Des CV de l'ancienne version de Lanjut sont peut-être encore sur cet ordinateur",
    "Puede que tus CV de la versión anterior de Lanjut sigan en este dispositivo",
    "Lebensläufe aus dem älteren Lanjut sind vielleicht noch auf diesem Computer",
    "Seus currículos do Lanjut antigo ainda podem estar neste computador",
    "旧版 Lanjut 的简历可能还在这台电脑上",
]);

pub const STEPS: [Word; 4] = [
    Ours([
        "Open the older Lanjut.",
        "Buka Lanjut versi lama.",
        "Ouvrez l'ancienne version de Lanjut.",
        "Abre la versión anterior de Lanjut.",
        "Öffne das ältere Lanjut.",
        "Abra o Lanjut antigo.",
        "打开旧版 Lanjut。",
    ]),
    Ours([
        "Go to “Profiles” and open a profile.",
        "Masuk ke “Profil”, lalu buka satu profil.",
        "Allez dans « Profils » et ouvrez un profil.",
        "Ve a «Profiles» y abre un perfil.",
        "Gehe zu „Profiles“ und öffne ein Profil.",
        "Vá para “Profiles” e abra um perfil.",
        "进入“Profiles”，打开一个档案。",
    ]),
    Ours([
        "Under “Backup”, choose “Download backup”. Do this once for each profile.",
        "Di bagian “Cadangan”, pilih “Unduh cadangan”. Lakukan sekali untuk setiap profil.",
        "Sous « Sauvegarde », choisissez « Télécharger la sauvegarde ». Faites-le une fois pour chaque profil.",
        "En «Backup», elige «Download backup». Hazlo una vez por cada perfil.",
        "Wähle unter „Backup“ die Option „Download backup“. Mache das einmal für jedes Profil.",
        "Em “Backup”, escolha “Download backup”. Faça isso uma vez para cada perfil.",
        "在“Backup”下选择“Download backup”。每个档案都要做一次。",
    ]),
    Ours([
        "Restore the first file here. For each other file, use “Restore from backup” in the profile menu.",
        "Pulihkan berkas pertama di sini. Untuk berkas lainnya, pakai “Pulihkan dari cadangan” di menu profil.",
        "Restaurez le premier fichier ici. Pour chaque autre fichier, utilisez « Restaurer une sauvegarde » dans le menu du profil.",
        "Restaura aquí el primer archivo. Para los demás, usa «Restaurar una copia» en el menú del perfil.",
        "Stelle die erste Datei hier wieder her. Nutze für jede weitere Datei „Aus Backup wiederherstellen“ im Profilmenü.",
        "Restaure o primeiro arquivo aqui. Para os outros, use “Restaurar backup” no menu do perfil.",
        "在这里恢复第一个文件。其他文件请用档案菜单中的“从备份恢复”。",
    ]),
];

/// Its uninstaller can delete its data.
pub const KEEP: Word = Ours([
    "Keep the older Lanjut until your résumés are here.",
    "Jangan hapus Lanjut versi lama sebelum CV-mu ada di sini.",
    "Gardez l'ancienne version de Lanjut jusqu'à ce que vos CV soient ici.",
    "Conserva la versión anterior de Lanjut hasta que tus CV estén aquí.",
    "Behalte das ältere Lanjut, bis deine Lebensläufe hier sind.",
    "Mantenha o Lanjut antigo até seus currículos estarem aqui.",
    "在简历全部转移到这里之前，请保留旧版 Lanjut。",
]);

pub const RESTORE: Word = Key("platform.emptyState.restoreButton");

/// It opens the release page of 1.8.2.
pub const DOWNLOAD: Word = Ours([
    "Download the older Lanjut",
    "Unduh Lanjut versi lama",
    "Télécharger l'ancienne version",
    "Descargar la versión anterior",
    "Älteres Lanjut herunterladen",
    "Baixar o Lanjut antigo",
    "下载旧版 Lanjut",
]);

#[cfg(test)]
mod tests {
    use lanjut_core::words::{LANGUAGES, word_in};

    use super::*;
    use crate::copy::shell;

    #[test]
    fn the_last_step_names_the_button_of_the_profile_menu() {
        let (Key(label), Ours(steps)) = (shell::RESTORE, STEPS[3]) else {
            panic!("the button or the step has another kind of text");
        };
        for (language, step) in LANGUAGES.into_iter().zip(steps) {
            let label = word_in(language, label);
            let quoted = [
                format!("“{label}”"),
                format!("« {label} »"),
                format!("«{label}»"),
                format!("„{label}“"),
            ];
            let named = quoted.iter().any(|name| step.contains(name.as_str()));
            assert!(named, "{language}: {step} does not name {label}");
        }
    }
}
