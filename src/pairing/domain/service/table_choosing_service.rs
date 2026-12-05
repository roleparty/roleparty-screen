use std::sync::Arc;

use crate::pairing::domain::model::DiscoveredTable;
use crate::pairing::domain::port::primary::ChooseTable;
use crate::pairing::domain::port::secondary::KnownTables;
use crate::pairing::domain::port::secondary::TableFinder;

pub struct TableChoosingService {
    pub finder: Arc<dyn TableFinder>,
    pub known_tables: Arc<dyn KnownTables>,
}

impl ChooseTable for TableChoosingService {
    fn invoke(&self) -> Option<DiscoveredTable> {
        let tables = self.finder.find_tables();
        let known_tables = self.known_tables.load();
        if let Some(known_table) = tables.iter().find(|table| known_tables.contains(&table.fingerprint)) {
            return Some(known_table.clone());
        }

        let unknown_table = tables.into_iter().next()?;
        self.known_tables.save(&unknown_table.fingerprint);
        Some(unknown_table)
    }
}

#[cfg(test)]
mod tests {
    use std::net::SocketAddr;
    use std::sync::Arc;
    use std::sync::Mutex;

    use crate::pairing::domain::model::DiscoveredTable;
    use crate::pairing::domain::port::primary::ChooseTable;
    use crate::pairing::domain::port::secondary::KnownTables;
    use crate::pairing::domain::port::secondary::TableFinder;
    use crate::pairing::domain::service::TableChoosingService;

    struct FixedFinder(Vec<DiscoveredTable>);

    impl TableFinder for FixedFinder {
        fn find_tables(&self) -> Vec<DiscoveredTable> {
            self.0.clone()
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
        let service = TableChoosingService { finder: Arc::new(FixedFinder(vec![])), known_tables: Arc::new(InMemoryKnownTables(Mutex::new(vec![]))) };

        let chosen = service.invoke();

        assert!(chosen.is_none());
    }

    #[test]
    fn prefers_a_known_table() {
        let finder = FixedFinder(vec![table("unknown"), table("known")]);
        let known_tables = Arc::new(InMemoryKnownTables(Mutex::new(vec!["known".to_string()])));
        let service = TableChoosingService { finder: Arc::new(finder), known_tables: known_tables.clone() };

        let chosen = service.invoke();

        assert_eq!(chosen, Some(table("known")));
        assert_eq!(*known_tables.0.lock().unwrap(), vec!["known".to_string()]);
    }

    #[test]
    fn remembers_the_first_table_when_none_is_known() {
        let finder = FixedFinder(vec![table("first"), table("second")]);
        let known_tables = Arc::new(InMemoryKnownTables(Mutex::new(vec![])));
        let service = TableChoosingService { finder: Arc::new(finder), known_tables: known_tables.clone() };

        let chosen = service.invoke();

        assert_eq!(chosen, Some(table("first")));
        assert_eq!(*known_tables.0.lock().unwrap(), vec!["first".to_string()]);
    }

    #[test]
    fn does_not_remember_anything_when_no_table_is_present() {
        let finder = FixedFinder(vec![]);
        let known_tables = Arc::new(InMemoryKnownTables(Mutex::new(vec![])));
        let service = TableChoosingService { finder: Arc::new(finder), known_tables: known_tables.clone() };

        service.invoke();

        assert!(known_tables.load().is_empty());
    }
}
