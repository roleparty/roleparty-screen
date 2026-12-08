use std::net::SocketAddr;
use std::sync::Arc;

use roleparty_contract_screen_table::Camera as CameraMessage;
use roleparty_contract_screen_table::transport::Fingerprint;
use tokio::runtime::Runtime;
use tokio::sync::watch;

use super::adapter::primary::listen_to_camera_moves;
use super::adapter::secondary::InfrastructuredTable;
use super::adapter::secondary::send_to_table;
use crate::ScreenWindow;
use crate::map::domain::MapModule;

pub fn load_map_module(runtime: &Runtime, table: SocketAddr, fingerprint: Fingerprint) -> Arc<MapModule> {
    let (camera_sender, camera_receiver) = watch::channel(CameraMessage { x: 0.0, y: 0.0, zoom: 1.0 });
    let (map_sender, map_receiver) = watch::channel(None);
    runtime.spawn(send_to_table(table, fingerprint, camera_receiver, map_receiver));
    Arc::new(MapModule::new(Arc::new(InfrastructuredTable { cameras: camera_sender, maps: map_sender })))
}

pub fn serve_camera_controls(window: &ScreenWindow, module: &MapModule) {
    listen_to_camera_moves(window, module.move_camera.clone());
}
