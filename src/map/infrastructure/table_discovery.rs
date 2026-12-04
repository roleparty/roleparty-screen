use std::error::Error;
use std::net::Ipv4Addr;
use std::net::SocketAddr;
use std::time::Duration;
use std::time::Instant;

use mdns_sd::ServiceDaemon;
use mdns_sd::ServiceEvent;
use roleparty_contract_screen_table::FINGERPRINT_PROPERTY;
use roleparty_contract_screen_table::SERVICE_TYPE;
use roleparty_contract_screen_table::transport::Fingerprint;

pub struct DiscoveredTable {
    pub address: SocketAddr,
    pub fingerprint: Fingerprint,
}

fn read_table(address: Option<Ipv4Addr>, port: u16, fingerprint: Option<&str>) -> Option<DiscoveredTable> {
    let address = SocketAddr::from((address?, port));
    let fingerprint = fingerprint?.parse().ok()?;
    Some(DiscoveredTable { address, fingerprint })
}

pub fn discover_table() -> Result<DiscoveredTable, Box<dyn Error>> {
    let daemon = ServiceDaemon::new()?;
    let receiver = daemon.browse(SERVICE_TYPE)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    while let Ok(event) = receiver.recv_deadline(deadline) {
        if let ServiceEvent::ServiceResolved(service) = event {
            let address = service.get_addresses_v4().into_iter().next();
            let fingerprint = service.get_property_val_str(FINGERPRINT_PROPERTY);
            if let Some(table) = read_table(address, service.port, fingerprint) {
                return Ok(table);
            }
        }
    }
    Err("no table".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use roleparty_contract_screen_table::transport::Identity;

    #[test]
    fn reads_a_complete_announcement() {
        let address = Ipv4Addr::new(192, 168, 1, 1);
        let fingerprint = generate_fingerprint();

        let table = read_table(Some(address), 9000, Some(&fingerprint)).unwrap();

        assert_eq!(table.address, SocketAddr::from((address, 9000)));
        assert_eq!(table.fingerprint.to_string(), fingerprint);
    }

    #[test]
    fn ignores_an_announcement_without_address() {
        let fingerprint = generate_fingerprint();

        assert!(read_table(None, 9001, Some(&fingerprint)).is_none());
    }

    #[test]
    fn ignores_an_announcement_without_fingerprint() {
        let address = Ipv4Addr::new(192, 168, 1, 1);

        assert!(read_table(Some(address), 9002, None).is_none());
    }

    #[test]
    fn ignores_an_invalid_fingerprint() {
        let address = Ipv4Addr::new(192, 168, 1, 1);
        let fingerprint = "invalid";

        assert!(read_table(Some(address), 9003, Some(fingerprint)).is_none());
    }

    fn generate_fingerprint() -> String {
        Identity::generate().unwrap().fingerprint().to_string()
    }
}
