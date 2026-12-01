use crate::map::domain::model::Camera;

pub trait Table: Send + Sync {
    fn show_camera(&self, camera: Camera);
}
