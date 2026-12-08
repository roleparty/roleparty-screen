use crate::map::domain::model::Camera;
use crate::map::domain::model::Map;

pub trait Table: Send + Sync {
    fn show_camera(&self, camera: Camera);
    fn show_map(&self, map: Map);
}
