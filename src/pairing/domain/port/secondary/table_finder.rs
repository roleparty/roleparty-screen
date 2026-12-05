use crate::pairing::domain::model::DiscoveredTable;

pub trait TableFinder: Send + Sync {
    fn find_tables(&self) -> Vec<DiscoveredTable>;
}
