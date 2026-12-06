use std::error::Error;

use crate::pairing::domain::model::DiscoveredTable;

pub trait TableFinder: Send + Sync {
    fn find_tables(&self) -> Result<Vec<DiscoveredTable>, Box<dyn Error>>;
}
