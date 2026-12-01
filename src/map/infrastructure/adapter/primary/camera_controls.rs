use std::sync::Arc;

use slint::ComponentHandle;

use crate::ScreenWindow;
use crate::map::domain::model::Camera;
use crate::map::domain::port::primary::MoveCamera;

pub fn listen_to_camera_moves(window: &ScreenWindow, move_camera: Arc<dyn MoveCamera>) {
    let weak = window.as_weak();

    window.on_camera_moved(move || {
        if let Some(window) = weak.upgrade() {
            move_camera.invoke(Camera { x: window.get_camera_x(), y: window.get_camera_y(), zoom: window.get_zoom() });
        }
    });
}
