use std::sync::Arc;

use crate::pairing::domain::port::primary::ChooseTable;
use crate::pairing::domain::port::secondary::KnownTables;
use crate::pairing::domain::port::secondary::TableFinder;
use crate::pairing::domain::service::TableChoosingService;

pub struct PairingModule {
    pub choose_table: Arc<dyn ChooseTable>,
}

impl PairingModule {
    pub fn new(finder: Arc<dyn TableFinder>, known_tables: Arc<dyn KnownTables>) -> Self {
        Self { choose_table: Arc::new(TableChoosingService { finder, known_tables }) }
    }
}
