use crossterm::{
    QueueableCommand,
    cursor::MoveTo,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
};
use std::io::{self, Write};

#[derive(Clone, Copy, PartialEq)] // needs this for chars.fill, indexes, and using != at 116
pub struct ColorRGB {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
impl ColorRGB {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
    pub const WHITE: Self = Self::new(255, 255, 255);
    pub const BLACK: Self = Self::new(0, 0, 0);
}

#[derive(Clone, Copy)] // needs this line to work with chars.fill and indexes
pub struct CharPixel {
    pub char: char,
    pub color: ColorRGB,
    pub bg_color: ColorRGB,
}
impl CharPixel {
    pub const fn new(c: char, color: ColorRGB, bg_col: ColorRGB) -> Self {
        Self {
            char: c,
            color: color,
            bg_color: bg_col,
        }
    }
    pub const BLANK: Self = Self {
        char: ' ',
        color: ColorRGB::BLACK,
        bg_color: ColorRGB::BLACK,
    };
}

pub struct Linebuffer {
    width: u16,
    height: u16,
    chars: Vec<CharPixel>,
    row_buffer: String,
}
impl Linebuffer {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            chars: vec![CharPixel::BLANK; usize::from(width) * usize::from(height)],
            row_buffer: String::with_capacity(usize::from(width)),
        }
    }
    pub fn width(&self) -> u16 {
        self.width
    }
    pub fn height(&self) -> u16 {
        self.height
    }
    pub fn size(&self) -> (u16, u16) {
        (self.width, self.height)
    }
    pub fn resize(&mut self, width: u16, height: u16) {
        if self.size() == (width, height) {
            return;
        }
        self.width = width;
        self.height = height;
        self.chars
            .resize(usize::from(width) * usize::from(height), CharPixel::BLANK);
        self.clear();
    }
    pub fn clear(&mut self) {
        self.chars.fill(CharPixel::BLANK);
    }
    pub fn fill(&mut self, value: CharPixel) {
        self.chars.fill(value);
    }
    pub fn set(&mut self, x: u16, y: u16, value: char) {
        self.set_with_color(x, y, value, ColorRGB::WHITE, ColorRGB::BLACK);
    }
    pub fn set_with_color(
        &mut self,
        x: u16,
        y: u16,
        value: char,
        color: ColorRGB,
        bg_color: ColorRGB,
    ) {
        if x >= self.width || y >= self.height {
            return;
        }
        let index = usize::from(y) * usize::from(self.width) + usize::from(x);
        self.chars[index] = CharPixel {
            char: value,
            color,
            bg_color,
        };
    }
    pub fn get(&self, x: u16, y: u16) -> Option<CharPixel> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = usize::from(y) * usize::from(self.width) + usize::from(x);
        Some(self.chars[index])
    }
    pub fn write_str(&mut self, x: u16, y: u16, text: &str, color: ColorRGB, bg_color: ColorRGB) {
        if x >= self.width || y >= self.height {
            return;
        }
        let available = usize::from(self.width - x);
        let start = usize::from(y) * usize::from(self.width) + usize::from(x);
        for (i, ch) in text.chars().take(available).enumerate() {
            self.chars[start + i] = CharPixel {
                char: ch,
                color,
                bg_color,
            };
        }
    }
    pub fn fill_row(&mut self, y: u16, x_start: u16, x_end: u16, value: CharPixel) {
        if y >= self.height || x_start >= self.width || x_start > x_end {
            return;
        }
        let x_end = x_end.min(self.width - 1);
        let offset = usize::from(y) * usize::from(self.width);
        let start = offset + usize::from(x_start);
        let end = offset + usize::from(x_end);
        self.chars[start..=end].fill(value);
    }
    pub fn draw(&mut self, out: &mut impl Write) -> io::Result<()> {
        if self.width == 0 || self.height == 0 {
            return Ok(());
        }
        let mut active_color: Option<ColorRGB> = None;
        let mut active_bg_color: Option<ColorRGB> = None;
        for (y, row) in self.chars.chunks(usize::from(self.width)).enumerate() {
            out.queue(MoveTo(0, y as u16))?;
            self.row_buffer.clear();
            for c in row {
                let fg_changed = active_color != Some(c.color);
                let bg_changed = active_bg_color != Some(c.bg_color);
                if fg_changed || bg_changed {
                    if !self.row_buffer.is_empty() {
                        out.queue(Print(self.row_buffer.as_str()))?;
                        self.row_buffer.clear();
                    }
                    if fg_changed {
                        out.queue(SetForegroundColor(Color::Rgb {
                            r: c.color.r,
                            g: c.color.g,
                            b: c.color.b,
                        }))?;
                        active_color = Some(c.color);
                    }
                    if bg_changed {
                        out.queue(SetBackgroundColor(Color::Rgb {
                            r: c.bg_color.r,
                            g: c.bg_color.g,
                            b: c.bg_color.b,
                        }))?;
                        active_bg_color = Some(c.bg_color);
                    }
                }
                self.row_buffer.push(c.char);
            }
            if !self.row_buffer.is_empty() {
                out.queue(Print(self.row_buffer.as_str()))?;
            }
        }
        out.queue(ResetColor)?;
        return Ok(());
    }
}
