use std::net::SocketAddr;

#[derive(Debug, Clone, PartialEq)]
pub struct DiscoveredTable {
    pub address: SocketAddr,
    pub fingerprint: String,
}
