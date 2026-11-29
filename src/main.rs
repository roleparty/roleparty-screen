use std::net::{IpAddr, SocketAddr};
use std::path::Path;

use roleparty_contract_screen_table::transport::{Fingerprint, connect};
use roleparty_contract_screen_table::{Camera, PORT, PROTOCOL};
use tokio::sync::watch;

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

    let (sender, receiver) = watch::channel(camera_of(&window));
    let weak = window.as_weak();
    window.on_camera_moved(move || {
        if let Some(window) = weak.upgrade() {
            sender.send_replace(camera_of(&window));
        }
    });

    let runtime = tokio::runtime::Runtime::new()?;
    runtime.spawn(send_camera(address, fingerprint, receiver));

    window.run()?;
    Ok(())
}

fn camera_of(window: &ScreenWindow) -> Camera {
    Camera { x: window.get_camera_x(), y: window.get_camera_y(), zoom: window.get_zoom() }
}

async fn send_camera(address: SocketAddr, fingerprint: Fingerprint, mut receiver: watch::Receiver<Camera>) {
    let connection = match connect(address, PROTOCOL, fingerprint).await {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("Cannot connect to the table: {error}");
            return;
        }
    };
    while receiver.changed().await.is_ok() {
        let camera = *receiver.borrow_and_update();
        if let Err(error) = connection.send_latest(&camera) {
            eprintln!("Cannot send the camera: {error}");
            return;
        }
    }
}
