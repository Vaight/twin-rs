use uuid::Uuid;

use crate::linebuffer::ColorRGB;

struct WindowPoint {
    x: u16,
    y: u16,
}

struct WindowGroup {
    display_name: String,
    border_fg: ColorRGB,
    border_bg: ColorRGB,
    title_fg: ColorRGB,
    title_bg: ColorRGB,
}

struct WindowInstance {
    position: WindowPoint,
    width: u16,
    height: u16,

    win_group: WindowGroup,
    win_UUID: String,
}

impl WindowInstance {
    pub fn new(pos : WindowPoint, wid: u16, hgt: u16, grp : WindowGroup) -> Self {
        Self {
            position: pos,
            width: wid,
            height: hgt,
            win_group: grp,
            win_UUID: Uuid::new_v4().to_string(), //uuid gen
        }
    }
}