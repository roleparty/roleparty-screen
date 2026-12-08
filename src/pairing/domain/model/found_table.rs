use crate::pairing::domain::model::DiscoveredTable;

pub struct FoundTable {
    pub table: DiscoveredTable,
    pub known: bool,
}
