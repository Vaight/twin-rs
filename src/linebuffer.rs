use crossterm::{QueueableCommand, cursor::MoveTo, style::Print};
use std::io::{self, Write};

pub struct Linebuffer {
    width: u16,
    height: u16,
    chars: Vec<char>,
    row_buffer: String,
}

impl Linebuffer {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            chars: vec![' '; usize::from(width) * usize::from(height)],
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
            .resize(usize::from(width) * usize::from(height), ' ');
        self.clear();
    }
    pub fn clear(&mut self) {
        self.chars.fill(' ');
    }
    pub fn fill(&mut self, value: char) {
        self.chars.fill(value);
    }
    pub fn set(&mut self, x: u16, y: u16, value: char) {
        if x >= self.width || y >= self.height {
            return;
        }
        let index = usize::from(y) * usize::from(self.width) + usize::from(x);
        self.chars[index] = value;
    }
    pub fn get(&self, x: u16, y: u16) -> Option<char> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = usize::from(y) * usize::from(self.width) + usize::from(x);
        Some(self.chars[index])
    }
    pub fn write_str(&mut self, x: u16, y: u16, text: &str) {
        if x >= self.width || y >= self.height {
            return;
        }
        let available = usize::from(self.width - x);
        let start = usize::from(y) * usize::from(self.width) + usize::from(x);
        for (i, ch) in text.chars().take(available).enumerate() {
            self.chars[start + i] = ch;
        }
    }
    pub fn fill_row(&mut self, y: u16, x_start: u16, x_end: u16, value: char) {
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
        for (y, row) in self.chars.chunks(usize::from(self.width)).enumerate() {
            self.row_buffer.clear();
            self.row_buffer.extend(row.iter().copied());
            out.queue(MoveTo(0, y as u16))?
                .queue(Print(self.row_buffer.as_str()))?;
        }
        return Ok(())
    }
}
