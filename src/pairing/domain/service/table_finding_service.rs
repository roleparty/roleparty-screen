use std::error::Error;
use std::sync::Arc;

use crate::pairing::domain::model::FoundTable;
use crate::pairing::domain::port::primary::FindTables;
use crate::pairing::domain::port::secondary::KnownTables;
use crate::pairing::domain::port::secondary::TableFinder;

pub struct TableFindingService {
    pub finder: Arc<dyn TableFinder>,
    pub known_tables: Arc<dyn KnownTables>,
}

impl FindTables for TableFindingService {
    fn invoke(&self) -> Result<Vec<FoundTable>, Box<dyn Error>> {
        let tables = self.finder.find_tables()?;
        let known_tables = self.known_tables.load();

        let found_tables = tables.iter().map(|table| FoundTable { table: table.clone(), known: known_tables.contains(&table.fingerprint) }).collect();
        Ok(found_tables)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::error::Error;
    use std::net::SocketAddr;
    use std::sync::Mutex;

    use crate::pairing::domain::model::DiscoveredTable;

    struct FixedFinder(Vec<DiscoveredTable>);

    impl TableFinder for FixedFinder {
        fn find_tables(&self) -> Result<Vec<DiscoveredTable>, Box<dyn Error>> {
            Ok(self.0.clone())
        }
    }

    struct InMemoryKnownTables(Mutex<Vec<String>>);

    impl KnownTables for InMemoryKnownTables {
        fn load(&self) -> Vec<String> {
            self.0.lock().unwrap().clone()
        }

        fn save(&self, fingerprint: &str) {
            self.0.lock().unwrap().push(fingerprint.to_string());
        }
    }

    fn table(fingerprint: &str) -> DiscoveredTable {
        DiscoveredTable { address: SocketAddr::from(([192, 168, 1, 1], 7878)), fingerprint: fingerprint.to_string() }
    }

    #[test]
    fn finds_nothing_when_no_table_is_present() {
        let service = TableFindingService { finder: Arc::new(FixedFinder(vec![])), known_tables: Arc::new(InMemoryKnownTables(Mutex::new(vec![]))) };

        let tables = service.invoke().unwrap();

        assert!(tables.is_empty());
    }

    #[test]
    fn marks_the_known_tables() {
        let finder = FixedFinder(vec![table("unknown"), table("known")]);
        let known_tables = Arc::new(InMemoryKnownTables(Mutex::new(vec!["known".to_string()])));
        let service = TableFindingService { finder: Arc::new(finder), known_tables: known_tables.clone() };

        let tables = service.invoke().unwrap();

        assert_eq!(tables.iter().find(|table| table.known).unwrap().table.fingerprint, "known");
        assert_eq!(tables.iter().find(|table| !table.known).unwrap().table.fingerprint, "unknown");
    }
}
