use std::path::PathBuf;
use std::sync::Arc;

use crate::pairing::domain::PairingModule;
use crate::pairing::infrastructure::adapter::secondary::InfrastructuredKnownTables;
use crate::pairing::infrastructure::adapter::secondary::InfrastructuredTableFinder;

pub fn load_pairing_module(config_directory: PathBuf) -> Arc<PairingModule> {
    let known_tables_file = config_directory.join("screen/known-tables");

    let finder = Arc::new(InfrastructuredTableFinder);
    let known_tables = Arc::new(InfrastructuredKnownTables { path: known_tables_file });
    Arc::new(PairingModule::new(finder, known_tables))
}
