use crate::render::Renderer;
use crate::windows::WindowManager;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct SharedState {
    pub renderer: Arc<Mutex<Renderer>>,
    pub winman: Arc<Mutex<WindowManager>>,
}
impl SharedState {
    pub fn new() -> Self {
        Self {
            renderer: Arc::new(Mutex::new(Renderer::new())),
            winman: Arc::new(Mutex::new(WindowManager::new())),
        }
    }
}
