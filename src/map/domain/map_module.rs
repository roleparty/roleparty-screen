use std::sync::Arc;

use super::port::primary::MoveCamera;
use super::port::primary::ShareMap;
use super::port::secondary::Table;
use super::service::CameraMovingService;
use super::service::MapSharingService;

pub struct MapModule {
    pub move_camera: Arc<dyn MoveCamera>,
    pub share_map: Arc<dyn ShareMap>,
}

impl MapModule {
    pub fn new(table: Arc<dyn Table>) -> Self {
        Self { move_camera: Arc::new(CameraMovingService { table: table.clone() }), share_map: Arc::new(MapSharingService { table }) }
    }
}
