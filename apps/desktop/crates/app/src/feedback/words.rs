//! What only this app says about a report. The other words are the web's
//! (`lanjut_core::feedback::words`).

use std::time::Duration;

use lanjut_core::feedback::Outcome;

use crate::word::Word::{self, Ours};

pub const SENT_HERE: Word = Ours([
    "What this app sends",
    "Yang dikirim aplikasi ini",
    "Ce que cette app envoie",
    "Lo que envía esta app",
    "Was diese App sendet",
    "O que este app envia",
    "这个应用会发送什么",
]);
pub const RELAY: Word = Ours([
    "Send posts this report to lanjut.org: the text above, your name if you enter one, and the technical details if they are on. Lanjut then files it as a public issue on GitHub.",
    "“Kirim” mengirim laporan ini ke lanjut.org: teks di atas, namamu kalau kamu isi, dan detail teknis kalau diaktifkan. Lanjut lalu membuatnya jadi issue publik di GitHub.",
    "« Envoyer » transmet ce signalement à lanjut.org : le texte ci-dessus, votre nom si vous l'indiquez et les détails techniques s'ils sont activés. Lanjut en fait ensuite un ticket public sur GitHub.",
    "«Enviar» manda este informe a lanjut.org: el texto de arriba, tu nombre si lo escribes y los detalles técnicos si están activados. Después, Lanjut crea una incidencia pública en GitHub.",
    "„Senden“ schickt diesen Bericht an lanjut.org: den Text oben, deinen Namen, falls du einen angibst, und die technischen Details, falls sie eingeschaltet sind. Lanjut legt damit ein öffentliches Issue auf GitHub an.",
    "“Enviar” manda este relato para lanjut.org: o texto acima, seu nome, se você informar um, e os detalhes técnicos, se estiverem ativados. Depois, o Lanjut abre uma issue pública no GitHub.",
    "点击“发送”后，这份报告会发到 lanjut.org：上面的文字、你填写的名字（如果有），以及技术详情（如果已开启）。然后 Lanjut 会把它作为公开的 issue 提交到 GitHub。",
]);
/// After `RELAY` and `GITHUB`, while no words of a title left the app.
pub const RELAY_ONLY: Word = Ours([
    "The app sends nothing else, and nothing before you press Send.",
    "Aplikasi tidak mengirim hal lain, dan tidak mengirim apa pun sebelum kamu menekan “Kirim”.",
    "L'app n'envoie rien d'autre, et rien avant que vous n'appuyiez sur « Envoyer ».",
    "La app no envía nada más, ni nada antes de que pulses «Enviar».",
    "Die App sendet sonst nichts, und nichts, bevor du auf „Senden“ drückst.",
    "O app não envia mais nada, e nada antes de você clicar em “Enviar”.",
    "应用不会发送其他内容，在你点击“发送”之前也不会发送任何内容。",
]);
pub const GITHUB_ONLY: Word = Ours([
    "The app sends nothing itself.",
    "Aplikasi sendiri tidak mengirim apa pun.",
    "L'app n'envoie rien elle-même.",
    "La app no envía nada por sí misma.",
    "Die App selbst sendet nichts.",
    "O app em si não envia nada.",
    "应用本身不会发送任何内容。",
]);
/// In the place of these two, after a search.
pub const ASKED: Word = Ours([
    "While you wrote the title, the app sent its words to lanjut.org to look for similar issues. It sends nothing else.",
    "Saat kamu menulis judul, aplikasi mengirim kata-katanya ke lanjut.org untuk mencari issue serupa. Selain itu, aplikasi tidak mengirim apa pun.",
    "Pendant que vous écriviez le titre, l'app a envoyé ses mots à lanjut.org pour chercher des tickets similaires. Elle n'envoie rien d'autre.",
    "Mientras escribías el título, la app envió sus palabras a lanjut.org para buscar incidencias parecidas. No envía nada más.",
    "Während du den Titel geschrieben hast, hat die App seine Wörter an lanjut.org geschickt, um ähnliche Issues zu suchen. Sonst sendet sie nichts.",
    "Enquanto você escrevia o título, o app enviou as palavras dele para lanjut.org para procurar issues parecidas. Ele não envia mais nada.",
    "在你填写标题时，应用把标题中的词发送到 lanjut.org，用来查找类似的 issue。除此之外不会发送任何内容。",
]);
pub const RELAY_NO_DETAILS: Word = Ours([
    "With the technical details off, the report says \"Not shared\" for the version and the system.",
    "Kalau detail teknis dimatikan, laporan menulis “Not shared” untuk versi dan sistem.",
    "Sans les détails techniques, le signalement indique « Not shared » pour la version et le système.",
    "Sin los detalles técnicos, el informe pone «Not shared» en la versión y el sistema.",
    "Ohne die technischen Details steht im Bericht bei Version und System „Not shared“.",
    "Sem os detalhes técnicos, o relato mostra “Not shared” para a versão e o sistema.",
    "关闭技术详情后，报告中的版本和系统会显示为“Not shared”。",
]);
pub const GITHUB: Word = Ours([
    "Your browser opens GitHub with the report in the address, and it becomes public only when you post it there.",
    "Browsermu membuka GitHub dengan laporan di alamatnya, dan laporan itu baru jadi publik saat kamu mengirimnya di sana.",
    "Votre navigateur ouvre GitHub avec le signalement dans l'adresse, et il ne devient public que lorsque vous le publiez là-bas.",
    "Tu navegador abre GitHub con el informe en la dirección, y solo se hace público cuando lo publicas allí.",
    "Dein Browser öffnet GitHub mit dem Bericht in der Adresse. Öffentlich wird er erst, wenn du ihn dort veröffentlichst.",
    "Seu navegador abre o GitHub com o relato no endereço, e ele só se torna público quando você o publica lá.",
    "浏览器会打开 GitHub，报告内容就在网址里，只有你在那里发布后才会公开。",
]);

pub const SENDING: Word = Ours([
    "Sending",
    "Mengirim",
    "Envoi",
    "Enviando",
    "Sendet",
    "Enviando",
    "发送中",
]);
pub const COPY: Word = Ours([
    "Copy the report",
    "Salin laporan",
    "Copier le signalement",
    "Copiar el informe",
    "Bericht kopieren",
    "Copiar o relato",
    "复制报告",
]);
pub const COPIED: Word = Ours([
    "Report copied",
    "Laporan disalin",
    "Signalement copié",
    "Informe copiado",
    "Bericht kopiert",
    "Relato copiado",
    "报告已复制",
]);
pub const ISSUES: Word = Ours([
    "See the issues on GitHub",
    "Lihat issue di GitHub",
    "Voir les tickets sur GitHub",
    "Ver las incidencias en GitHub",
    "Issues auf GitHub ansehen",
    "Ver as issues no GitHub",
    "在 GitHub 上查看 issue",
]);
pub const CUT: Word = Ours([
    "The report is too long for the address, so GitHub opens with its start only. Copy the report and paste it over the text there.",
    "Laporannya terlalu panjang untuk alamat, jadi GitHub hanya terbuka dengan bagian awalnya. Salin laporan, lalu tempel untuk mengganti teks di sana.",
    "Le signalement est trop long pour l'adresse, donc GitHub s'ouvre avec le début seulement. Copiez le signalement et collez-le à la place du texte là-bas.",
    "El informe es demasiado largo para la dirección, así que GitHub se abre solo con el principio. Copia el informe y pégalo allí en lugar del texto.",
    "Der Bericht ist zu lang für die Adresse, deshalb öffnet GitHub nur mit seinem Anfang. Kopiere den Bericht und ersetze damit den Text dort.",
    "O relato é longo demais para o endereço, então o GitHub abre só com o começo. Copie o relato e cole no lugar do texto de lá.",
    "报告太长，网址里放不下，所以 GitHub 只会显示开头部分。请复制报告，并粘贴替换那里的文字。",
]);

const KEPT: Word = Ours([
    "{what} Your text is still here.",
    "{what} Teksmu masih ada di sini.",
    "{what} Votre texte est toujours là.",
    "{what} Tu texto sigue aquí.",
    "{what} Dein Text ist noch da.",
    "{what} Seu texto continua aqui.",
    "{what}你写的内容还在这里。",
]);

const LATER: Word = Ours([
    "in a while",
    "beberapa saat lagi",
    "dans un moment",
    "dentro de un rato",
    "in einer Weile",
    "daqui a pouco",
    "过一会儿",
]);
const MINUTE: Word = Ours([
    "in a minute",
    "sebentar lagi",
    "dans une minute",
    "dentro de un minuto",
    "in einer Minute",
    "daqui a um minuto",
    "一分钟后",
]);
const MINUTES: Word = Ours([
    "in about {count} minutes",
    "sekitar {count} menit lagi",
    "dans environ {count} minutes",
    "dentro de unos {count} minutos",
    "in etwa {count} Minuten",
    "daqui a cerca de {count} minutos",
    "大约 {count} 分钟后",
]);
const HOURS: Word = Ours([
    "in about {count} hours",
    "sekitar {count} jam lagi",
    "dans environ {count} heures",
    "dentro de unas {count} horas",
    "in etwa {count} Stunden",
    "daqui a cerca de {count} horas",
    "大约 {count} 小时后",
]);
const TOO_LARGE: Word = Ours([
    "The report is too long to send",
    "Laporannya terlalu panjang untuk dikirim",
    "Le signalement est trop long pour être envoyé",
    "El informe es demasiado largo para enviarlo",
    "Der Bericht ist zu lang zum Senden",
    "O relato é longo demais para enviar",
    "报告太长，无法发送",
]);
const NO_ADDRESS: Word = Ours([
    "This copy of the app cannot send reports",
    "Aplikasi ini tidak bisa mengirim laporan",
    "Cette copie de l'app ne peut pas envoyer de signalements",
    "Esta copia de la app no puede enviar informes",
    "Diese Kopie der App kann keine Berichte senden",
    "Esta cópia do app não consegue enviar relatos",
    "这个应用副本无法发送报告",
]);
const ON_ITS_WAY: Word = Ours([
    "The report is still on its way",
    "Laporannya masih dalam perjalanan",
    "Le signalement est encore en route",
    "El informe todavía está en camino",
    "Der Bericht ist noch unterwegs",
    "O relato ainda está a caminho",
    "报告还在发送途中",
]);
const RATE: Word = Ours([
    "Too many reports from your network",
    "Terlalu banyak laporan dari jaringanmu",
    "Trop de signalements depuis votre réseau",
    "Demasiados informes desde tu red",
    "Zu viele Berichte aus deinem Netzwerk",
    "Muitos relatos da sua rede",
    "来自你的网络的报告太多",
]);
const DAILY: Word = Ours([
    "Lanjut cannot take more reports today",
    "Lanjut tidak bisa menerima laporan lagi hari ini",
    "Lanjut ne peut plus recevoir de signalements aujourd'hui",
    "Lanjut no puede recibir más informes hoy",
    "Lanjut kann heute keine Berichte mehr annehmen",
    "O Lanjut não pode receber mais relatos hoje",
    "Lanjut 今天无法接收更多报告",
]);
const GITHUB_REFUSED: Word = Ours([
    "GitHub did not take the report",
    "GitHub tidak menerima laporannya",
    "GitHub n'a pas accepté le signalement",
    "GitHub no aceptó el informe",
    "GitHub hat den Bericht nicht angenommen",
    "O GitHub não aceitou o relato",
    "GitHub 没有接受这份报告",
]);
const UNCONFIRMED: Word = Ours([
    "The report may be on GitHub already",
    "Laporannya mungkin sudah ada di GitHub",
    "Le signalement est peut-être déjà sur GitHub",
    "Puede que el informe ya esté en GitHub",
    "Der Bericht ist vielleicht schon auf GitHub",
    "O relato talvez já esteja no GitHub",
    "报告可能已经在 GitHub 上了",
]);
const CLOSED: Word = Ours([
    "Lanjut cannot take reports right now",
    "Lanjut sedang tidak bisa menerima laporan",
    "Lanjut ne peut pas recevoir de signalements pour le moment",
    "Lanjut no puede recibir informes en este momento",
    "Lanjut kann gerade keine Berichte annehmen",
    "O Lanjut não pode receber relatos agora",
    "Lanjut 暂时无法接收报告",
]);
const NOT_YET: Word = Ours([
    "Lanjut cannot take reports from this app yet",
    "Lanjut belum bisa menerima laporan dari aplikasi ini",
    "Lanjut ne peut pas encore recevoir de signalements de cette app",
    "Lanjut aún no puede recibir informes de esta app",
    "Lanjut kann noch keine Berichte aus dieser App annehmen",
    "O Lanjut ainda não pode receber relatos deste app",
    "Lanjut 还无法接收来自这个应用的报告",
]);
const NOT_REACHED: Word = Ours([
    "The app could not reach lanjut.org",
    "Aplikasi tidak bisa menghubungi lanjut.org",
    "L'app n'a pas pu joindre lanjut.org",
    "La app no pudo conectar con lanjut.org",
    "Die App konnte lanjut.org nicht erreichen",
    "O app não conseguiu acessar lanjut.org",
    "应用无法连接 lanjut.org",
]);
const NO_ANSWER: Word = Ours([
    "No clear answer came back",
    "Tidak ada jawaban yang jelas",
    "Aucune réponse claire n'est revenue",
    "No llegó una respuesta clara",
    "Es kam keine klare Antwort zurück",
    "Não veio uma resposta clara",
    "没有收到明确的回复",
]);
const NOT_SENT: Word = Ours([
    "It did not send",
    "Gagal terkirim",
    "L'envoi a échoué",
    "No se envió",
    "Das Senden hat nicht geklappt",
    "Não foi enviado",
    "发送失败",
]);
const SHORTEN: Word = Ours([
    "Make it shorter, or post it on GitHub yourself.",
    "Persingkat laporannya, atau kirim sendiri di GitHub.",
    "Raccourcissez-le, ou publiez-le vous-même sur GitHub.",
    "Acórtalo o publícalo tú en GitHub.",
    "Kürze ihn oder veröffentliche ihn selbst auf GitHub.",
    "Encurte o relato ou publique-o você mesmo no GitHub.",
    "请缩短内容，或自己在 GitHub 上发布。",
]);
const POST: Word = Ours([
    "You can post it on GitHub yourself.",
    "Kamu bisa mengirimnya sendiri di GitHub.",
    "Vous pouvez le publier vous-même sur GitHub.",
    "Puedes publicarlo tú en GitHub.",
    "Du kannst ihn selbst auf GitHub veröffentlichen.",
    "Você mesmo pode publicá-lo no GitHub.",
    "你可以自己在 GitHub 上发布。",
]);
const GET_LINK: Word = Ours([
    "Press Send again {wait} to get its link. The same report is not filed twice.",
    "Tekan “Kirim” lagi {wait} untuk mendapat tautannya. Laporan yang sama tidak dibuat dua kali.",
    "Appuyez à nouveau sur « Envoyer » {wait} pour obtenir son lien. Un même signalement n'est pas créé deux fois.",
    "Pulsa «Enviar» de nuevo {wait} para obtener el enlace. El mismo informe no se crea dos veces.",
    "Drücke {wait} noch einmal auf „Senden“, um den Link zu bekommen. Derselbe Bericht wird nicht zweimal angelegt.",
    "Clique em “Enviar” de novo {wait} para receber o link. O mesmo relato não é criado duas vezes.",
    "请{wait}再次点击“发送”以获取链接。同一份报告不会重复提交。",
]);
const SEND_AGAIN: Word = Ours([
    "Press Send again.",
    "Tekan “Kirim” lagi.",
    "Appuyez à nouveau sur « Envoyer ».",
    "Pulsa «Enviar» de nuevo.",
    "Drücke noch einmal auf „Senden“.",
    "Clique em “Enviar” de novo.",
    "请再次点击“发送”。",
]);
const TRY_IN: Word = Ours([
    "Try again {wait}, or post it on GitHub yourself.",
    "Coba lagi {wait}, atau kirim sendiri di GitHub.",
    "Réessayez {wait}, ou publiez-le vous-même sur GitHub.",
    "Inténtalo de nuevo {wait} o publícalo tú en GitHub.",
    "Versuche es {wait} noch einmal oder veröffentliche ihn selbst auf GitHub.",
    "Tente de novo {wait} ou publique-o você mesmo no GitHub.",
    "请{wait}重试，或自己在 GitHub 上发布。",
]);
const LOOK: Word = Ours([
    "GitHub did not confirm it, so the app does not send it again. Look for it in the list of issues first.",
    "GitHub belum memastikannya, jadi aplikasi tidak mengirimnya lagi. Cari dulu di daftar issue.",
    "GitHub ne l'a pas confirmé, donc l'app ne le renvoie pas. Cherchez-le d'abord dans la liste des tickets.",
    "GitHub no lo confirmó, así que la app no lo envía otra vez. Búscalo primero en la lista de incidencias.",
    "GitHub hat ihn nicht bestätigt, deshalb sendet die App ihn nicht noch einmal. Suche ihn zuerst in der Liste der Issues.",
    "O GitHub não confirmou, então o app não envia de novo. Procure primeiro na lista de issues.",
    "GitHub 没有确认，所以应用不会再次发送。请先在 issue 列表中查找。",
]);
const OUR_MISTAKE: Word = Ours([
    "This is a mistake in the app, not in what you wrote (answer {status}). You can post it on GitHub yourself.",
    "Ini kesalahan di aplikasi, bukan di tulisanmu (jawaban {status}). Kamu bisa mengirimnya sendiri di GitHub.",
    "C'est une erreur de l'app, pas de votre texte (réponse {status}). Vous pouvez le publier vous-même sur GitHub.",
    "Es un error de la app, no de lo que escribiste (respuesta {status}). Puedes publicarlo tú en GitHub.",
    "Das ist ein Fehler in der App, nicht in deinem Text (Antwort {status}). Du kannst ihn selbst auf GitHub veröffentlichen.",
    "É um erro do app, não do que você escreveu (resposta {status}). Você mesmo pode publicá-lo no GitHub.",
    "这是应用的错误，不是你写的内容有问题（返回 {status}）。你可以自己在 GitHub 上发布。",
]);
const UNKNOWN_ANSWER: Word = Ours([
    "The site gave an answer that the app does not know ({status}). Try again later, or post it on GitHub yourself.",
    "Situs memberi jawaban yang tidak dikenal aplikasi ({status}). Coba lagi nanti, atau kirim sendiri di GitHub.",
    "Le site a donné une réponse que l'app ne connaît pas ({status}). Réessayez plus tard, ou publiez-le vous-même sur GitHub.",
    "El sitio dio una respuesta que la app no conoce ({status}). Inténtalo más tarde o publícalo tú en GitHub.",
    "Die Website hat eine Antwort gegeben, die die App nicht kennt ({status}). Versuche es später noch einmal oder veröffentliche ihn selbst auf GitHub.",
    "O site deu uma resposta que o app não conhece ({status}). Tente mais tarde ou publique-o você mesmo no GitHub.",
    "网站返回了应用不认识的回复（{status}）。请稍后重试，或自己在 GitHub 上发布。",
]);
const CONNECTION: Word = Ours([
    "Check your connection and press Send again, or post it on GitHub yourself.",
    "Periksa koneksimu dan tekan “Kirim” lagi, atau kirim sendiri di GitHub.",
    "Vérifiez votre connexion et appuyez à nouveau sur « Envoyer », ou publiez-le vous-même sur GitHub.",
    "Revisa tu conexión y pulsa «Enviar» de nuevo, o publícalo tú en GitHub.",
    "Prüfe deine Verbindung und drücke noch einmal auf „Senden“, oder veröffentliche ihn selbst auf GitHub.",
    "Verifique sua conexão e clique em “Enviar” de novo, ou publique-o você mesmo no GitHub.",
    "请检查网络连接并再次点击“发送”，或自己在 GitHub 上发布。",
]);
const MAKE_SURE: Word = Ours([
    "The report may have arrived. Press Send again to make sure: the same report is not filed twice.",
    "Laporannya mungkin sudah sampai. Tekan “Kirim” lagi untuk memastikan: laporan yang sama tidak dibuat dua kali.",
    "Le signalement est peut-être arrivé. Appuyez à nouveau sur « Envoyer » pour en être sûr : un même signalement n'est pas créé deux fois.",
    "Puede que el informe haya llegado. Pulsa «Enviar» de nuevo para asegurarte: el mismo informe no se crea dos veces.",
    "Der Bericht ist vielleicht angekommen. Drücke zur Sicherheit noch einmal auf „Senden“: Derselbe Bericht wird nicht zweimal angelegt.",
    "O relato pode ter chegado. Clique em “Enviar” de novo para ter certeza: o mesmo relato não é criado duas vezes.",
    "报告可能已经送达。请再次点击“发送”确认：同一份报告不会重复提交。",
]);
const TRY_LATER: Word = Ours([
    "Try again later, or post it on GitHub yourself.",
    "Coba lagi nanti, atau kirim sendiri di GitHub.",
    "Réessayez plus tard, ou publiez-le vous-même sur GitHub.",
    "Inténtalo más tarde o publícalo tú en GitHub.",
    "Versuche es später noch einmal oder veröffentliche ihn selbst auf GitHub.",
    "Tente mais tarde ou publique-o você mesmo no GitHub.",
    "请稍后重试，或自己在 GitHub 上发布。",
]);

fn with_kept(text: &str) -> String {
    KEPT.fill(&[("what", &text)])
}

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
        return LATER.into();
    };
    let minutes = time.as_secs().div_ceil(60);
    match minutes {
        0 | 1 => MINUTE.into(),
        2..=90 => MINUTES.fill(&[("count", &minutes)]),
        _ => HOURS.fill(&[("count", &minutes.div_ceil(60))]),
    }
}

impl Trouble {
    pub fn title(&self) -> Word {
        let Self::Answer(outcome) = self else {
            return match self {
                Self::TooLarge => TOO_LARGE,
                _ => NO_ADDRESS,
            };
        };
        match outcome {
            Outcome::InProgress { .. } => ON_ITS_WAY,
            Outcome::RateLimited { .. } => RATE,
            Outcome::DailyLimit { .. } => DAILY,
            Outcome::GithubRefused => GITHUB_REFUSED,
            Outcome::Unconfirmed => UNCONFIRMED,
            Outcome::Disabled | Outcome::LimiterUnavailable => CLOSED,
            Outcome::Unexpected { status: 404 | 405 } => NOT_YET,
            Outcome::NotReached => NOT_REACHED,
            Outcome::NoAnswer => NO_ANSWER,
            _ => NOT_SENT,
        }
    }

    pub fn body(&self) -> String {
        let Self::Answer(outcome) = self else {
            return match self {
                Self::TooLarge => with_kept(SHORTEN.text()),
                _ => with_kept(POST.text()),
            };
        };
        let what: String = match outcome {
            Outcome::InProgress { wait: time } => GET_LINK.fill(&[("wait", &wait(*time))]),
            Outcome::IdReused => SEND_AGAIN.into(),
            Outcome::RateLimited { wait: time } | Outcome::DailyLimit { wait: time } => {
                TRY_IN.fill(&[("wait", &wait(*time))])
            }
            Outcome::Unconfirmed => LOOK.into(),
            Outcome::Refused { status } => OUR_MISTAKE.fill(&[("status", status)]),
            Outcome::Unexpected { status } if !matches!(status, 404 | 405) => {
                UNKNOWN_ANSWER.fill(&[("status", status)])
            }
            Outcome::NotReached => CONNECTION.into(),
            Outcome::NoAnswer => MAKE_SURE.into(),
            _ => TRY_LATER.into(),
        };
        with_kept(&what)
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
            assert!(
                trouble.body().ends_with("Your text is still here."),
                "{trouble:?}"
            );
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
