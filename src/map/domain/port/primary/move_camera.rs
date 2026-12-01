use crate::map::domain::model::Camera;

pub trait MoveCamera: Send + Sync {
    fn invoke(&self, camera: Camera);
}
