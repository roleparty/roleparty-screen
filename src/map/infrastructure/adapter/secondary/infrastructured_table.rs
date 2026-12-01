use std::net::SocketAddr;

use roleparty_contract_screen_table::Camera as CameraMessage;
use roleparty_contract_screen_table::PROTOCOL;
use roleparty_contract_screen_table::transport::{Fingerprint, connect};
use tokio::sync::watch;

use crate::map::domain::model::Camera;
use crate::map::domain::port::secondary::Table;

pub struct InfrastructuredTable {
    pub cameras: watch::Sender<CameraMessage>,
}

impl Table for InfrastructuredTable {
    fn show_camera(&self, camera: Camera) {
        self.cameras.send_replace(CameraMessage { x: camera.x, y: camera.y, zoom: camera.zoom });
    }
}

pub async fn send_cameras_to_table(address: SocketAddr, fingerprint: Fingerprint, mut cameras: watch::Receiver<CameraMessage>) {
    let connection = match connect(address, PROTOCOL, fingerprint).await {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("Cannot connect to the table: {error}");
            return;
        }
    };
    while cameras.changed().await.is_ok() {
        let camera = *cameras.borrow_and_update();
        if let Err(error) = connection.send_latest(&camera) {
            eprintln!("Cannot send the camera: {error}");
            return;
        }
    }
}
