use std::sync::Arc;

use crate::pairing::domain::port::primary::FindTables;
use crate::pairing::domain::port::primary::PairTable;
use crate::pairing::domain::port::secondary::KnownTables;
use crate::pairing::domain::port::secondary::TableFinder;
use crate::pairing::domain::service::TableFindingService;
use crate::pairing::domain::service::TablePairingService;

pub struct PairingModule {
    pub find_tables: Arc<dyn FindTables>,
    pub pair_table: Arc<dyn PairTable>,
}

impl PairingModule {
    pub fn new(finder: Arc<dyn TableFinder>, known_tables: Arc<dyn KnownTables>) -> Self {
        Self {
            find_tables: Arc::new(TableFindingService { finder, known_tables: known_tables.clone() }),
            pair_table: Arc::new(TablePairingService { known_tables }),
        }
    }
}
