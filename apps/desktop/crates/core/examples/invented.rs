//! Fills a folder with invented résumés, for a start of the app without the
//! data of a person: `cargo run -p lanjut-core --example invented -- <folder>`.

use lanjut_core::model::sample;
use lanjut_core::store::Store;
use serde_json::json;

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    let store = Store::open(folder).expect("the folder opens");
    for (language, title) in [("en", "Test one"), ("zh", "测试")] {
        let saved = store.save_resume(&sample(language, title), None);
        assert!(saved.is_ok(), "{title} is not saved");
    }
    let settings = [
        ("animation", json!("off")),
        ("language", json!("en")),
        ("theme", json!("light")),
        (
            "seenTours",
            json!(["editor", "editor-sheet", "library", "template"]),
        ),
    ];
    for (key, value) in settings {
        store.save_setting(key, value).expect("a setting is saved");
    }
}
