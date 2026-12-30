//! The text of an import that found no place in a résumé. It waits beside the
//! résumé, in a file of its own, until the person dismisses it.

use std::{fs, io};

use super::{Store, file_name, write_atomic};

impl Store {
    fn leftovers_path(&self, id: &str) -> std::path::PathBuf {
        self.root.join("leftovers").join(file_name(id))
    }

    /// Keeps the text in place of what was there. No text removes the file.
    pub fn save_leftovers(&self, id: &str, items: &[String]) -> io::Result<()> {
        let path = self.leftovers_path(id);
        if items.is_empty() {
            return match fs::remove_file(path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        fs::create_dir_all(self.root.join("leftovers"))?;
        write_atomic(&path, serde_json::to_string(items)?.as_bytes())
    }

    /// The text for a résumé. A file that cannot be read gives none.
    pub fn leftovers(&self, id: &str) -> Vec<String> {
        fs::read_to_string(self.leftovers_path(id))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Resume;

    #[test]
    fn leftovers_stay_until_they_or_the_resume_go() {
        let root = std::env::temp_dir().join(format!("lanjut-{}", crate::model::new_id()));
        let store = Store::open(&root).unwrap();
        let resume = Resume::blank("Imported");
        store.save_resume(&resume, None).unwrap();
        let items = vec!["One\ntwo".to_string(), "é".into()];
        assert!(store.leftovers(&resume.id).is_empty());
        store.save_leftovers(&resume.id, &items).unwrap();
        assert_eq!(store.leftovers(&resume.id), items);
        store.save_leftovers(&resume.id, &[]).unwrap();
        store.save_leftovers(&resume.id, &[]).unwrap();
        assert!(store.leftovers(&resume.id).is_empty());
        store.save_leftovers(&resume.id, &items).unwrap();
        store.delete_resume(&resume.id).unwrap();
        assert!(store.leftovers(&resume.id).is_empty());
        fs::remove_dir_all(root).unwrap();
    }
}
