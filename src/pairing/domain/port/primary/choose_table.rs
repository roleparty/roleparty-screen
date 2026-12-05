use crate::pairing::domain::model::DiscoveredTable;

pub trait ChooseTable: Send + Sync {
    fn invoke(&self) -> Option<DiscoveredTable>;
}
