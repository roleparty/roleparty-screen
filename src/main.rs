mod map;

use std::net::{IpAddr, SocketAddr};
use std::path::Path;

use roleparty_contract_screen_table::PORT;
use roleparty_contract_screen_table::transport::Fingerprint;

use crate::map::infrastructure::{load_map_module, serve_camera_controls};

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(map), Some(table), Some(fingerprint)) = (arguments.next(), arguments.next(), arguments.next()) else {
        return Err("usage: roleparty-screen <map> <table address> <table fingerprint>".into());
    };
    let address = SocketAddr::new(table.parse::<IpAddr>()?, PORT);
    let fingerprint: Fingerprint = fingerprint.parse()?;

    let window = ScreenWindow::new()?;
    window.set_map(slint::Image::load_from_path(Path::new(&map))?);

    let runtime = tokio::runtime::Runtime::new()?;
    let module = load_map_module(&runtime, address, fingerprint);
    serve_camera_controls(&window, &module);

    window.run()?;
    Ok(())
}
