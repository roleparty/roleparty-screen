use std::sync::Arc;

use crate::map::domain::model::Camera;
use crate::map::domain::port::primary::MoveCamera;
use crate::map::domain::port::secondary::Table;

pub struct CameraMovingService {
    pub table: Arc<dyn Table>,
}

impl MoveCamera for CameraMovingService {
    fn invoke(&self, camera: Camera) {
        self.table.show_camera(camera);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use crate::map::domain::model::Map;

    use super::*;

    #[derive(Default)]
    struct RecordingTable {
        cameras: Mutex<Vec<Camera>>,
    }

    impl Table for RecordingTable {
        fn show_camera(&self, camera: Camera) {
            self.cameras.lock().unwrap().push(camera);
        }

        fn show_map(&self, _: Map) {}
    }

    #[test]
    fn sends_the_moved_camera_to_the_table() {
        let table = Arc::new(RecordingTable::default());
        let service = CameraMovingService { table: table.clone() };
        let camera = Camera { x: 1500.0, y: 1236.0, zoom: 0.5 };

        service.invoke(camera);

        assert_eq!(*table.cameras.lock().unwrap(), vec![camera]);
    }
}
