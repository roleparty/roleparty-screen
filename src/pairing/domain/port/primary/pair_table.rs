use crate::pairing::domain::model::DiscoveredTable;

pub trait PairTable: Send + Sync {
    fn invoke(&self, table: &DiscoveredTable);
}
