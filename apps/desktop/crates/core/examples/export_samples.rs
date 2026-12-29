//! Writes each sample in each template as a PDF, to look at them or to read
//! them with another parser: `cargo run --example export_samples -- <folder>`.

use lanjut_core::model::sample;
use lanjut_core::pdf::to_pdf;
use lanjut_core::presets::Preset;
use lanjut_core::templates::Template;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args().nth(1).ok_or("give a folder")?;
    for template in Template::ALL {
        for language in ["en", "id", "fr", "es", "de", "pt", "zh"] {
            let mut resume = sample(language, "Sample");
            resume.template_id = template.id().into();
            let name = format!("{folder}/{}-{language}.pdf", template.id());
            std::fs::write(name, to_pdf(&resume)?)?;
        }
    }
    // Each plain look on the person that the web app's gallery shows it with.
    for template in Template::ALL {
        let preset = Preset::plain(template);
        let name = format!("{folder}/preset-{}.pdf", preset.id());
        std::fs::write(name, to_pdf(&preset.sample("en"))?)?;
    }
    Ok(())
}
