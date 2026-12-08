use std::sync::Arc;

use crate::pairing::domain::model::DiscoveredTable;
use crate::pairing::domain::port::primary::PairTable;
use crate::pairing::domain::port::secondary::KnownTables;

pub struct TablePairingService {
    pub known_tables: Arc<dyn KnownTables>,
}

impl PairTable for TablePairingService {
    fn invoke(&self, table: &DiscoveredTable) {
        let known_tables = self.known_tables.load();

        if !known_tables.contains(&table.fingerprint) {
            self.known_tables.save(&table.fingerprint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::net::SocketAddr;
    use std::sync::Mutex;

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
    fn remembers_a_new_table() {
        let unknown_table = table("fingerprint");
        let known_tables = Arc::new(InMemoryKnownTables(Mutex::new(vec![])));
        let service = TablePairingService { known_tables: known_tables.clone() };

        service.invoke(&unknown_table);

        assert_eq!(*known_tables.0.lock().unwrap(), vec!["fingerprint".to_string()]);
    }

    #[test]
    fn does_not_remember_a_known_table_twice() {
        let already_known_table = table("fingerprint");
        let known_tables = Arc::new(InMemoryKnownTables(Mutex::new(vec![already_known_table.fingerprint.clone()])));
        let service = TablePairingService { known_tables: known_tables.clone() };

        service.invoke(&already_known_table);

        assert_eq!(*known_tables.0.lock().unwrap(), vec!["fingerprint".to_string()]);
    }
}
