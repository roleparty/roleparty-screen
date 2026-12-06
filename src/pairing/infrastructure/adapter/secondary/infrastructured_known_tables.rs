use std::fs;
use std::fs::OpenOptions;
use std::io;
use std::io::Write;
use std::path::PathBuf;

use crate::pairing::domain::port::secondary::KnownTables;

pub struct InfrastructuredKnownTables {
    pub path: PathBuf,
}

impl InfrastructuredKnownTables {
    fn append(&self, fingerprint: &str) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut file = OpenOptions::new().append(true).create(true).open(&self.path)?;
        writeln!(file, "{fingerprint}")?;
        Ok(())
    }
}

impl KnownTables for InfrastructuredKnownTables {
    fn load(&self) -> Vec<String> {
        fs::read_to_string(&self.path).unwrap_or_default().lines().map(str::to_string).collect()
    }

    fn save(&self, fingerprint: &str) {
        if let Err(error) = self.append(fingerprint) {
            eprintln!("cannot remember the table: {error}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_nothing_without_a_file() {
        let path = std::env::temp_dir().join("roleparty-screen-knows_nothing_without_a_file");
        let _ = fs::remove_file(&path);
        let known_tables = InfrastructuredKnownTables { path };

        let tables = known_tables.load();

        assert!(tables.is_empty());
    }

    #[test]
    fn remembers_a_saved_fingerprint() {
        let path = std::env::temp_dir().join("roleparty-screen-remembers_a_saved_fingerprint");
        let _ = fs::remove_file(&path);
        let known_tables = InfrastructuredKnownTables { path };
        let fingerprint = "fingerprint";

        known_tables.save(fingerprint);

        let tables = known_tables.load();

        assert_eq!(tables, [fingerprint]);
    }

    #[test]
    fn keeps_every_saved_fingerprint() {
        let path = std::env::temp_dir().join("roleparty-screen-keeps_every_saved_fingerprint");
        let _ = fs::remove_file(&path);
        let known_tables = InfrastructuredKnownTables { path };
        let fingerprints = ["fingerprint_1", "fingerprint_2", "fingerprint_3"];

        for fingerprint in fingerprints {
            known_tables.save(fingerprint);
        }

        let tables = known_tables.load();
        assert_eq!(tables, fingerprints);
    }
}
