use std::sync::Arc;

use crate::map::domain::model::Map;
use crate::map::domain::port::primary::ShareMap;
use crate::map::domain::port::secondary::Table;

pub struct MapSharingService {
    pub table: Arc<dyn Table>,
}

impl ShareMap for MapSharingService {
    fn invoke(&self, map: Map) {
        self.table.show_map(map);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::map::domain::model::Camera;

    #[derive(Default)]
    struct RecordingTable {
        map: Mutex<Option<Map>>,
    }

    impl Table for RecordingTable {
        fn show_camera(&self, _: Camera) {}

        fn show_map(&self, map: Map) {
            *self.map.lock().unwrap() = Some(map);
        }
    }

    #[test]
    fn sends_the_shared_map_to_the_table() {
        let table = Arc::new(RecordingTable::default());
        let service = MapSharingService { table: table.clone() };

        let map = Map { content: vec![1, 2, 3] };

        service.invoke(map.clone());

        assert_eq!(*table.map.lock().unwrap(), Some(map));
    }
}
