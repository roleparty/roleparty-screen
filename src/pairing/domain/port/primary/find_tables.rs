use std::error::Error;

use crate::pairing::domain::model::FoundTable;

pub trait FindTables: Send + Sync {
    fn invoke(&self) -> Result<Vec<FoundTable>, Box<dyn Error>>;
}
