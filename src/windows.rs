use crate::linebuffer::ColorRGB;
use uuid::Uuid;

pub struct WindowPoint {
    pub x: u16,
    pub y: u16,
}

pub struct WindowGroup {
    pub display_name: String,
    pub border_fg: ColorRGB,
    pub border_bg: ColorRGB,
    pub title_fg: ColorRGB,
    pub title_bg: ColorRGB,
    pub fill_color: ColorRGB,
}
impl WindowGroup {
    pub const INVALID: Self = Self {
        display_name: String::new(),
        border_fg: ColorRGB::BLACK,
        border_bg: ColorRGB::BLACK,
        title_fg: ColorRGB::BLACK,
        title_bg: ColorRGB::BLACK,
        fill_color: ColorRGB::BLACK,
    };
}

pub struct WindowInstance {
    pub position: WindowPoint,
    pub width: u16,
    pub height: u16,
    pub win_group: WindowGroup,
    pub win_uuid: Uuid,
}
impl WindowInstance {
    pub fn new(pos: WindowPoint, wid: u16, hgt: u16, grp: WindowGroup) -> Self {
        Self {
            position: pos,
            width: wid,
            height: hgt,
            win_group: grp,
            win_uuid: Uuid::new_v4(),
        }
    }
    pub const INVALID: Self = Self {
        position: WindowPoint { x: 0, y: 0 },
        width: 0,
        height: 0,
        win_group: WindowGroup::INVALID,
        win_uuid: Uuid::max(),
    };
    pub fn contains(&self, x: u16, y: u16) -> bool {
        x >= self.position.x
            && y >= self.position.y
            && x - self.position.x < self.width
            && y - self.position.y < self.height
    }
}
static INVALID_WINDOW: WindowInstance = WindowInstance::INVALID;

pub struct WindowManager {
    winsts: Vec<WindowInstance>,
}
impl WindowManager {
    pub fn new() -> Self {
        Self { winsts: Vec::new() }
    }
    pub fn create_window(
        &mut self,
        pos: WindowPoint,
        width: u16,
        height: u16,
        group: WindowGroup,
    ) -> Uuid {
        let window = WindowInstance::new(pos, width, height, group);
        let uuid = window.win_uuid;
        self.winsts.push(window);
        uuid
    }
    pub fn remove_window(&mut self, uuid: Uuid) -> bool {
        if let Some(index) = self.get_window_index(uuid) {
            self.winsts.remove(index);
            return true;
        }
        false
    }
    pub fn get_window_at(&self, x: u16, y: u16) -> Uuid {
        for window in self.winsts.iter().rev() {
            if window.contains(x, y) {
                return window.win_uuid;
            }
        }
        Uuid::max()
    }
    pub fn bring_to_front(&mut self, uuid: Uuid) {
        if let Some(index) = self.get_window_index(uuid) {
            if index == self.winsts.len() - 1 {
                return;
            }
            let window = self.winsts.remove(index);
            self.winsts.push(window);
        }
    }
    pub fn send_to_back(&mut self, uuid: Uuid) {
        if let Some(index) = self.get_window_index(uuid) {
            if index == 0 {
                return;
            }
            let window = self.winsts.remove(index);
            self.winsts.insert(0, window);
        }
    }
    pub fn does_window_exist(&self, uuid: Uuid) -> bool {
        self.winsts.iter().any(|w| w.win_uuid == uuid)
    }
    pub fn get_window_by_uuid(&self, uuid: Uuid) -> &WindowInstance {
        self.winsts
            .iter()
            .find(|w| w.win_uuid == uuid)
            .unwrap_or(&INVALID_WINDOW)
    }
    pub fn get_window_by_uuid_mut(&mut self, uuid: Uuid) -> Option<&mut WindowInstance> {
        self.winsts.iter_mut().find(|w| w.win_uuid == uuid)
    }
    fn get_window_index(&self, uuid: Uuid) -> Option<usize> {
        self.winsts.iter().position(|w| w.win_uuid == uuid)
    }
    pub fn get_active_window(&self) -> Uuid {
        self.winsts
            .last()
            .map(|w| w.win_uuid)
            .unwrap_or(Uuid::max())
    }
    pub fn move_window(&mut self, uuid: Uuid, pos: WindowPoint) {
        if let Some(window) = self.get_window_by_uuid_mut(uuid) {
            window.position = pos;
        }
    }
    pub fn resize_window(&mut self, uuid: Uuid, width: u16, height: u16) {
        if let Some(window) = self.get_window_by_uuid_mut(uuid) {
            window.width = width;
            window.height = height;
        }
    }
    pub fn get_windows(&self) -> &[WindowInstance] {
        &self.winsts
    }
    pub fn window_count(&self) -> usize {
        self.winsts.len()
    }
    pub fn clear(&mut self) {
        self.winsts.clear();
    }
}

impl Default for WindowManager {
    fn default() -> Self {
        Self::new()
    }
}
