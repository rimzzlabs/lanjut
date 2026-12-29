//! The rules of the editor's controls, against what the web code gives.

use lanjut_core::links::{self, Link};
use lanjut_core::model::{Resume, Section, sample};
use lanjut_core::registry::SectionKind;
use lanjut_core::sections::{self, Order};
use lanjut_core::styling::{self, Group, Hex, Measure};
use serde_json::Value;

fn fixture(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_link_field_reads_and_writes_as_in_the_web_app() {
    let fixture = fixture("links");
    for (id, prefix) in fixture["prefixes"].as_object().unwrap() {
        assert_eq!(links::platform_of(id).unwrap().prefix, prefix.as_str());
    }
    for case in fixture["cases"].as_array().unwrap() {
        let text = |key: &str| case[key].as_str().unwrap();
        let (id, url) = (text("platform"), text("url"));
        let name = format!("{id}: {url}");
        assert_eq!(links::handle(id, url), text("handle"), "{name}");
        assert_eq!(links::is_off_prefix(id, url), case["offPrefix"], "{name}");
        assert_eq!(links::from_handle(id, url), text("fromHandle"), "{name}");
        let link = Link {
            id: "x".into(),
            platform: links::platform_of(id).unwrap().id,
            url: url.into(),
        };
        assert_eq!(links::is_unusable(&link), case["unusable"], "{name}");
        for (next, expected) in case["switched"].as_object().unwrap() {
            assert_eq!(links::switched(&link, next), *expected, "{name} to {next}");
        }
    }
}

#[test]
fn a_pasted_address_moves_a_link_to_its_platform() {
    let link = |platform: &'static str, url: &str| Link {
        id: "x".into(),
        platform,
        url: url.into(),
    };
    let typed = links::typed(&link("website", ""), "https://github.com/ada");
    assert_eq!(typed, ("github", "github.com/ada".into()));
    let typed = links::typed(&link("github", "github.com/ad"), "ada");
    assert_eq!(typed, ("github", "github.com/ada".into()));
}

#[test]
fn the_section_orders_are_those_of_the_web_app() {
    let fixture = fixture("sections");
    let names = ["experience-first", "skills-first"];
    for (order, name) in Order::ALL.into_iter().zip(names) {
        let mut resume = sample("en", "Sample");
        resume.sections.reverse();
        assert_eq!(Order::of(&resume), None);
        order.apply(&mut resume);
        assert_eq!(Order::of(&resume), Some(order));
        let kinds: Vec<_> = resume.sections.iter().map(|s| s.type_id.clone()).collect();
        let expected: Vec<_> = fixture["orders"][name]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .filter(|kind| kinds.iter().any(|known| known == kind))
            .collect();
        assert_eq!(kinds, expected);
    }
}

#[test]
fn a_custom_section_changes_its_layout_as_in_the_web_app() {
    let fixture = fixture("sections");
    let cases = fixture["custom"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let section: Section = serde_json::from_value(case["section"].clone()).unwrap();
        for (list, name) in [(true, "list"), (false, "rich")] {
            let mut resume = Resume::blank("Blank");
            resume.sections = vec![section.clone()];
            sections::set_variant(&mut resume, &section.id, list);
            let fields: Vec<_> = resume.sections[0]
                .entries
                .iter()
                .map(|entry| serde_json::to_value(&entry.fields).unwrap())
                .collect();
            assert_eq!(
                Value::from(fields),
                case[name],
                "{} as {name}",
                section.title
            );
        }
    }
}

#[test]
fn a_drop_moves_a_section_but_never_the_summary() {
    let mut resume = sample("en", "Sample");
    let ids: Vec<_> = resume.sections.iter().map(|s| s.id.clone()).collect();
    sections::move_to(&mut resume, &ids[1], &ids[3]);
    assert_eq!(resume.sections[3].id, ids[1]);
    sections::move_to(&mut resume, &ids[3], &ids[0]);
    sections::move_to(&mut resume, &ids[0], &ids[3]);
    assert_eq!(resume.sections[0].id, ids[0]);
}

#[test]
fn an_entry_goes_to_its_place_when_its_dates_change() {
    let mut resume = sample("en", "Sample");
    let section = resume.section_of(SectionKind::Experience).unwrap().clone();
    let first = section.entries[0].id.clone();
    lanjut_core::edit::set_plain(&mut resume, (&section.id, &first), "endDate", "Jan 1990");
    sections::place_by_date(&mut resume, &section.id, &first);
    let entries = &resume.section_of(SectionKind::Experience).unwrap().entries;
    assert_eq!(entries.last().unwrap().id, first);
}

#[test]
fn density_and_resets_go_back_to_the_template() {
    let mut resume = sample("en", "Sample");
    for density in [0, 2, 1] {
        styling::set_density(&mut resume, density);
        assert_eq!(styling::density_of(&resume), Some(density));
    }
    assert!(Group::Spacing.is_default(&resume));
    Measure::Lines.write(&mut resume, 1.95);
    assert_eq!(styling::density_of(&resume), None);
    Measure::Name.write(&mut resume, 1.0);
    assert_eq!(serde_json::to_string(&resume.name_scale).unwrap(), "1");
    styling::set_color(&mut resume, "link", Some("#1d4ed8"));
    styling::set_label(&mut resume, "email", "Mail");
    for group in [
        Group::Typography,
        Group::Spacing,
        Group::ContactLabels,
        Group::Colors,
    ] {
        group.reset(&mut resume);
        assert!(group.is_default(&resume), "{group:?}");
    }
}

#[test]
fn a_color_that_is_too_light_is_refused() {
    assert_eq!(
        styling::read_hex("name", "#1D4"),
        Hex::Low(styling_ratio("#11dd44"))
    );
    assert_eq!(
        styling::read_hex("name", "1d4ed8"),
        Hex::Fine("#1d4ed8".into())
    );
    assert_eq!(styling::read_hex("name", "1d4e"), Hex::Partial);
    assert_eq!(styling::read_hex("name", "blue"), Hex::Invalid);
}

fn styling_ratio(hex: &str) -> f64 {
    lanjut_core::colors::contrast_on_paper(hex)
}

#[test]
fn a_photo_is_a_small_square_and_another_file_is_refused() {
    let mut png = Vec::new();
    image::RgbaImage::from_pixel(400, 300, image::Rgba([0, 0, 0, 0]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let photo = lanjut_core::photo::from_file(&png).unwrap();
    let square = lanjut_core::photo::square(&photo).unwrap();
    assert_eq!(square.dimensions(), (256, 256));
    assert_eq!(square.get_pixel(9, 9).0, [255; 4]);
    assert_eq!(lanjut_core::photo::from_file(b"text"), None);
}
