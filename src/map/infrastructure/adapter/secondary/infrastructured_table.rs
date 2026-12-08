use std::net::SocketAddr;

use roleparty_contract_screen_table::Camera as CameraMessage;
use roleparty_contract_screen_table::Map as MapMessage;
use roleparty_contract_screen_table::PROTOCOL;
use roleparty_contract_screen_table::transport::Connection;
use roleparty_contract_screen_table::transport::Fingerprint;
use roleparty_contract_screen_table::transport::connect;
use tokio::sync::watch;

use crate::map::domain::model::Camera;
use crate::map::domain::model::Map;
use crate::map::domain::port::secondary::Table;

pub struct InfrastructuredTable {
    pub cameras: watch::Sender<CameraMessage>,
    pub maps: watch::Sender<Option<MapMessage>>,
}

impl Table for InfrastructuredTable {
    fn show_camera(&self, camera: Camera) {
        self.cameras.send_replace(CameraMessage { x: camera.x, y: camera.y, zoom: camera.zoom });
    }

    fn show_map(&self, map: Map) {
        self.maps.send_replace(Some(MapMessage { content: map.content }));
    }
}

pub async fn send_to_table(
    address: SocketAddr,
    fingerprint: Fingerprint,
    cameras: watch::Receiver<CameraMessage>,
    maps: watch::Receiver<Option<MapMessage>>,
) {
    let connection = match connect(address, PROTOCOL, fingerprint).await {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("Cannot connect to the table: {error}");
            return;
        }
    };

    tokio::join!(send_cameras(&connection, cameras), send_maps(&connection, maps));
}

async fn send_cameras(connection: &Connection, mut cameras: watch::Receiver<CameraMessage>) {
    while cameras.changed().await.is_ok() {
        let camera = *cameras.borrow_and_update();
        if let Err(error) = connection.send_latest(&camera) {
            eprintln!("Cannot send the camera: {error}");
            return;
        }
    }
}

async fn send_maps(connection: &Connection, mut maps: watch::Receiver<Option<MapMessage>>) {
    while maps.changed().await.is_ok() {
        let Some(map) = maps.borrow_and_update().clone() else { continue };

        match connection.open_stream().await {
            Ok(mut stream) => {
                if let Err(error) = stream.send(&map).await {
                    eprintln!("Cannot send the map: {error}");
                }
            }
            Err(error) => eprintln!("Cannot open a stream to the table: {error}"),
        }
    }
}
