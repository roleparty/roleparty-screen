use std::net::SocketAddr;
use std::sync::Arc;

use roleparty_contract_screen_table::Camera as CameraMessage;
use roleparty_contract_screen_table::transport::Fingerprint;
use tokio::runtime::Runtime;
use tokio::sync::watch;

use super::adapter::primary::listen_to_camera_moves;
use super::adapter::secondary::{InfrastructuredTable, send_cameras_to_table};
use crate::ScreenWindow;
use crate::map::domain::MapModule;

pub fn load_map_module(runtime: &Runtime, table: SocketAddr, fingerprint: Fingerprint) -> Arc<MapModule> {
    let (sender, receiver) = watch::channel(CameraMessage { x: 0.0, y: 0.0, zoom: 1.0 });
    runtime.spawn(send_cameras_to_table(table, fingerprint, receiver));
    Arc::new(MapModule::new(Arc::new(InfrastructuredTable { cameras: sender })))
}

pub fn serve_camera_controls(window: &ScreenWindow, module: &MapModule) {
    listen_to_camera_moves(window, module.move_camera.clone());
}
