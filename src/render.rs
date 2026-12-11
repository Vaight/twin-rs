use crate::linebuffer::CharPixel;
use crate::linebuffer::ColorRGB;
use crate::linebuffer::Linebuffer;
use crossterm::{ExecutableCommand, QueueableCommand, cursor, style, terminal};
use std::io::{self, Write};

const TMPFILL: CharPixel = CharPixel {
    char: '#',
    color: ColorRGB::new(255, 0, 0),
    bg_color: ColorRGB::new(50, 0, 0),
};
const TMPBGCHAR: CharPixel = CharPixel::BLANK;

pub struct Point {
    pub x: u16,
    pub y: u16,
}
pub struct Line {
    pub start: Point,
    pub end: Point,
    pub color: ColorRGB,
    pub bg_color: ColorRGB,
}
pub struct Rect {
    pub start: Point,
    pub end: Point,
    pub color: ColorRGB,
    pub bg_color: ColorRGB,
}
pub struct Outline {
    pub start: Point,
    pub end: Point,
    pub color: ColorRGB,
    pub bg_color: ColorRGB,
}
pub struct Text {
    pub pos: Point,
    pub string: String,
    pub color: ColorRGB,
    pub bg_color: ColorRGB,
}
pub struct Window {
    pub outline: Outline,
    pub title: String,
    pub color: ColorRGB,
    pub bg_color: ColorRGB,
    pub fill_color: ColorRGB,
}

pub enum RenderObj {
    Point(Point),
    Line(Line),
    Rect(Rect),
    Outline(Outline),
    Text(Text),
    Window(Window),
}

pub struct Renderer {
    pub tickref: u64,
    pipeline: Vec<RenderObj>,
    linebuffer: Linebuffer,
    header_text: Text,
    taskbar_bg: Rect,
}

impl Renderer {
    pub fn new() -> Self {
        let (width, height) = get_term_size();
        Self {
            tickref: 0,
            header_text: Text {
                pos: Point { x: 0, y: 0 },
                string: "".to_string(),
                color: ColorRGB::WHITE,
                bg_color: ColorRGB::BLACK,
            },
            taskbar_bg: Rect {
                start: Point { x: 0, y: 0 },
                end: Point { x: 0, y: 0 },
                color: ColorRGB::BLACK,
                bg_color: ColorRGB::new(15, 15, 15),
            },
            pipeline: Vec::new(),
            linebuffer: Linebuffer::new(width, height),
        }
    }
    pub fn push(&mut self, render_obj: RenderObj) {
        self.pipeline.push(render_obj);
    }
    pub fn clear(&mut self) {
        self.pipeline.clear();
    }
    pub fn update(&mut self) -> io::Result<()> {
        let (width, height) = terminal::size()?;
        self.linebuffer.resize(width, height);
        self.linebuffer.fill(TMPBGCHAR);
        let tmptck = self.tickref;
        self.header_text.string =
            format!("twin-rs prototype 0.0.4 - {width}x{height} term - {tmptck} ticks - api http://0.0.0.0:42069").to_string();
        self.header_text.pos = Point {
            x: width / 2 - get_text_length(&self.header_text) / 2,
            y: 0,
        };
        draw_text(&mut self.linebuffer, &self.header_text);
        self.taskbar_bg.start = Point {
            x: 0,
            y: height - 1,
        };
        self.taskbar_bg.end = Point {
            x: width - 1,
            y: height - 1,
        };
        draw_rect(&mut self.linebuffer, &self.taskbar_bg);
        for render_obj in &self.pipeline {
            match render_obj {
                RenderObj::Point(p) => draw_point(&mut self.linebuffer, p),
                RenderObj::Line(l) => draw_line(&mut self.linebuffer, l),
                RenderObj::Rect(r) => draw_rect(&mut self.linebuffer, r),
                RenderObj::Outline(o) => draw_outline(&mut self.linebuffer, o),
                RenderObj::Text(t) => draw_text(&mut self.linebuffer, t),
                RenderObj::Window(w) => draw_window(&mut self.linebuffer, w),
            }
        }
        let mut out = io::BufWriter::new(io::stdout().lock());
        out.queue(style::ResetColor)?;
        self.linebuffer.draw(&mut out)?;
        return out.flush();
    }
}

pub fn disable_line_wrap() -> io::Result<()> {
    io::stdout().execute(terminal::DisableLineWrap)?;
    return Ok(());
}
pub fn enable_line_wrap() -> io::Result<()> {
    io::stdout().execute(terminal::EnableLineWrap)?;
    return Ok(());
}
pub fn enter_altscreen() -> io::Result<()> {
    io::stdout().execute(terminal::EnterAlternateScreen)?;
    return Ok(());
}
pub fn exit_altscreen() -> io::Result<()> {
    io::stdout().execute(terminal::LeaveAlternateScreen)?;
    return Ok(());
}

pub fn initialize() -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.queue(terminal::EnterAlternateScreen)?
        .queue(terminal::DisableLineWrap)?
        .queue(cursor::Hide)?
        .queue(terminal::Clear(terminal::ClearType::All))?
        .queue(cursor::MoveTo(0, 0))?;
    return out.flush();
}

pub fn cleanup() -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.queue(style::ResetColor)?
        .queue(terminal::EnableLineWrap)?
        .queue(cursor::Show)?
        .queue(terminal::LeaveAlternateScreen)?;
    return out.flush();
}

fn get_text_length(txt: &Text) -> u16 {
    return txt.string.len() as u16;
}

fn draw_point(buffer: &mut Linebuffer, p: &Point) {
    buffer.set_with_color(p.x, p.y, TMPFILL.char, TMPFILL.color, TMPFILL.bg_color);
}
fn draw_text(buffer: &mut Linebuffer, t: &Text) {
    buffer.write_str(t.pos.x, t.pos.y, &t.string, t.color, t.bg_color);
}
fn draw_rect(buffer: &mut Linebuffer, rect: &Rect) {
    let x_min = rect.start.x.min(rect.end.x);
    let x_max = rect.start.x.max(rect.end.x);
    let y_min = rect.start.y.min(rect.end.y);
    let y_max = rect.start.y.max(rect.end.y);
    for y in y_min..=y_max {
        buffer.fill_row(
            y,
            x_min,
            x_max,
            CharPixel {
                char: ' ',
                color: rect.color,
                bg_color: rect.bg_color,
            },
        );
    }
}
fn draw_outline(buffer: &mut Linebuffer, rect: &Outline) {
    let x_min = rect.start.x.min(rect.end.x);
    let x_max = rect.start.x.max(rect.end.x);
    let y_min = rect.start.y.min(rect.end.y);
    let y_max = rect.start.y.max(rect.end.y);
    for x in x_min..=x_max {
        buffer.set_with_color(x, y_min, '─', rect.color, rect.bg_color);
        buffer.set_with_color(x, y_max, '─', rect.color, rect.bg_color);
    }
    for y in (u32::from(y_min) + 1)..u32::from(y_max) {
        buffer.set_with_color(x_min, y as u16, '│', rect.color, rect.bg_color);
        buffer.set_with_color(x_max, y as u16, '│', rect.color, rect.bg_color);
    }
    buffer.set_with_color(x_min, y_min, '┌', rect.color, rect.bg_color);
    buffer.set_with_color(x_max, y_min, '┐', rect.color, rect.bg_color);
    buffer.set_with_color(x_min, y_max, '└', rect.color, rect.bg_color);
    buffer.set_with_color(x_max, y_max, '┘', rect.color, rect.bg_color);
}
fn draw_window(buffer: &mut Linebuffer, win: &Window) {
    let x_min = win.outline.start.x.min(win.outline.end.x);
    let x_max = win.outline.start.x.max(win.outline.end.x);
    let y_min = win.outline.start.y.min(win.outline.end.y);
    let y_max = win.outline.start.y.max(win.outline.end.y);
    draw_rect(
        buffer,
        &Rect {
            start: Point { x: x_min, y: y_min },
            end: Point { x: x_max, y: y_max },
            color: win.fill_color,
            bg_color: win.fill_color,
        },
    );
    draw_outline(buffer, &win.outline);
    if x_max - x_min < 10 {
        return;
    }
    let title_start = x_min + 2;
    let title_end = x_max - 9;
    if title_start <= title_end {
        let title_width = (title_end - title_start + 1) as usize;
        for (i, c) in win.title.chars().take(title_width).enumerate() {
            buffer.set_with_color(title_start + i as u16, y_min, c, win.color, win.bg_color);
        }
    }
    buffer.set_with_color(x_max, y_max, '%', win.outline.color, win.outline.bg_color);
    buffer.set_with_color(
        x_max.saturating_sub(1),
        y_max,
        ' ',
        win.outline.color,
        win.outline.bg_color,
    );
    buffer.set_with_color(
        x_max,
        y_max.saturating_sub(1),
        ' ',
        win.outline.color,
        win.outline.bg_color,
    );
    buffer.fill_row(
        y_min,
        x_max - 8,
        x_max - 2,
        CharPixel {
            char: ' ',
            color: win.outline.color,
            bg_color: win.outline.bg_color,
        },
    );
    buffer.set_with_color(x_max - 3, y_min, '✕', win.color, win.bg_color);
    buffer.set_with_color(x_max - 5, y_min, '□', win.color, win.bg_color);
    buffer.set_with_color(x_max - 7, y_min, '-', win.color, win.bg_color);
}

fn draw_line(buffer: &mut Linebuffer, line: &Line) {
    let mut x = i32::from(line.start.x);
    let mut y = i32::from(line.start.y);
    let x_end = i32::from(line.end.x);
    let y_end = i32::from(line.end.y);
    let dx = (x_end - x).abs();
    let dy = -(y_end - y).abs();
    let sx = if x < x_end { 1 } else { -1 };
    let sy = if y < y_end { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        buffer.set_with_color(
            x as u16,
            y as u16,
            TMPFILL.char,
            TMPFILL.color,
            TMPFILL.bg_color,
        );
        if x == x_end && y == y_end {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

pub fn get_term_size() -> (u16, u16) {
    terminal::size().unwrap_or((0, 0))
}
pub fn get_term_size_as_point() -> Point {
    let (width, height) = get_term_size();
    return Point {
        x: width,
        y: height,
    };
}
