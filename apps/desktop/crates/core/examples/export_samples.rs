//! Writes each sample in each template as a PDF, to look at them or to read
//! them with another parser: `cargo run --example export_samples -- <folder>`.

use lanjut_core::layout::Template;
use lanjut_core::model::sample;
use lanjut_core::pdf::to_pdf;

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
    Ok(())
}
