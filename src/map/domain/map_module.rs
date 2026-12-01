use std::sync::Arc;

use super::port::primary::MoveCamera;
use super::port::secondary::Table;
use super::service::CameraMovingService;

pub struct MapModule {
    pub move_camera: Arc<dyn MoveCamera>,
}

impl MapModule {
    pub fn new(table: Arc<dyn Table>) -> Self {
        Self { move_camera: Arc::new(CameraMovingService { table }) }
    }
}
