//! A day in words, as `Intl.DateTimeFormat` writes a long date.

const MONTHS: [(&str, [&str; 12]); 6] = [
    (
        "en",
        [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
    ),
    (
        "id",
        [
            "Januari",
            "Februari",
            "Maret",
            "April",
            "Mei",
            "Juni",
            "Juli",
            "Agustus",
            "September",
            "Oktober",
            "November",
            "Desember",
        ],
    ),
    (
        "fr",
        [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ],
    ),
    (
        "es",
        [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ],
    ),
    (
        "de",
        [
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ],
    ),
    (
        "pt",
        [
            "janeiro",
            "fevereiro",
            "março",
            "abril",
            "maio",
            "junho",
            "julho",
            "agosto",
            "setembro",
            "outubro",
            "novembro",
            "dezembro",
        ],
    ),
];

/// A `YYYY-MM-DD` day in the words of a language. Another text stays as it is.
pub fn long(language: &str, day: &str) -> String {
    let Ok(date) = day.parse::<jiff::civil::Date>() else {
        return day.into();
    };
    let (year, month, day) = (date.year(), date.month(), date.day());
    if language == "zh" {
        return format!("{year}年{month}月{day}日");
    }
    let names = MONTHS.iter().find(|(id, _)| *id == language);
    let name = names.unwrap_or(&MONTHS[0]).1[usize::from(month.unsigned_abs()) - 1];
    match language {
        "id" | "fr" => format!("{day} {name} {year}"),
        "es" | "pt" => format!("{day} de {name} de {year}"),
        "de" => format!("{day}. {name} {year}"),
        _ => format!("{name} {day}, {year}"),
    }
}
