// for rendering, the origin (0,0) is located at the top left.

use crossterm::{
    QueueableCommand, cursor::{self}, style::{self, Color::{Blue, White}, Stylize}, terminal::{self, Clear},
};
use std::io::{self, Write};

pub struct Point {
    // point at pos x, y
    pub x: u16,
    pub y: u16,
}

pub struct Line {
    // line from start point to end point
    pub start: Point,
    pub end: Point,
}

pub struct Rect {
    // rectangle from start point to end point
    pub start: Point,
    pub end: Point,
}

pub struct Outline {
    // hollow rectangle from start point to end point
    pub start: Point,
    pub end: Point,
}

pub struct Text {
    // text at a point
    pub pos: Point,
    pub string: String,
}

pub struct Window {
    // a desktop window.
    pub title: String,
    pub rect: Rect,
    pub resizable: bool,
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
    pipeline: Vec<RenderObj>, // fat list of objects. implicitly objects later in the list get drawn on top.
    pub wallpaper: Outline,
    pub test_window: Window,
}

impl Renderer {
    // renderer implementation

    pub fn new() -> Self {
        // initializer
        Self {
            wallpaper: Outline {
                start: Point { x: 0, y: 0 },
                end: Point { x: 0, y: 0 },
            },
            test_window: Window {
                title: String::from(" Test Window "),
                rect: Rect {
                    start: Point { x: 10, y: 10 },
                    end: Point { x: 60, y: 30 },
                },
                resizable: true,
            },
            pipeline: Vec::new(),
        }
    }

    pub fn push(&mut self, render_obj: RenderObj) {
        // add obj to list
        self.pipeline.push(render_obj);
    }

    pub fn clear(&mut self) {
        // clear list
        self.pipeline.clear();
    }

    pub fn update(&self) -> io::Result<()> {
        // draw objects in list
        let mut out = io::BufWriter::new(io::stdout().lock());
        out.queue(cursor::Hide)?;
        write!(out, "\x1B[2J\x1B[H")?;
        queue_outline(&mut out, &self.wallpaper)?;
        queue_window(&mut out, &self.test_window)?;
        for render_obj in &self.pipeline {
            match render_obj {
                RenderObj::Point(p) => queue_point(&mut out, p)?,
                RenderObj::Line(l) => queue_line(&mut out, l)?,
                RenderObj::Rect(r) => queue_rect(&mut out, r)?,
                RenderObj::Outline(o) => queue_outline(&mut out, o)?,
                RenderObj::Text(t) => queue_text(&mut out, t)?,
                RenderObj::Window(w) => queue_window(&mut out, w)?,
            }
        }
        out.flush()
    }
}

// fixes scrolling via autowrapping
pub fn disable_line_wrap() {
    print!("\x1B[?7l");
}
pub fn enable_line_wrap() {
    print!("\x1B[?7h");
}
// terminal emulator alternate screens
pub fn enter_altscreen() {
    print!("\x1B[?1049h");
}
pub fn exit_altscreen() {
    print!("\x1B[?1049l");
}

// draw a singular point
fn queue_point(out: &mut impl Write, p: &Point) -> io::Result<()> {
    out.queue(cursor::MoveTo(p.x, p.y))?
        .queue(style::PrintStyledContent("#".white()))?;
    Ok(())
}

// draw text at a point
fn queue_text(out: &mut impl Write, t: &Text) -> io::Result<()> {
    out
        .queue(cursor::MoveTo(t.pos.x, t.pos.y))?
        .queue(style::Print("fix this"))? // t.string cant be moved
    ;
    Ok(())
}

// draw a rectange between two points (corners)
fn queue_rect(out: &mut impl Write, rect: &Rect) -> io::Result<()> {
    let x_min = rect.start.x.min(rect.end.x);
    let x_max = rect.start.x.max(rect.end.x);
    let y_min = rect.start.y.min(rect.end.y);
    let y_max = rect.start.y.max(rect.end.y);
    for x in x_min..=x_max {
        for y in y_min..=y_max {
            out.queue(cursor::MoveTo(x, y))?
                .queue(style::PrintStyledContent("#".white()))?;
        }
    }
    Ok(())
}

//draw demo windows, they don't do anything yet
fn queue_window(out: &mut impl Write, win: &Window) -> io::Result<()> {
    let x_min = win.rect.start.x.min(win.rect.end.x);
    let x_max = win.rect.start.x.max(win.rect.end.x);
    let y_min = win.rect.start.y.min(win.rect.end.y);
    let y_max = win.rect.start.y.max(win.rect.end.y);
    for x in x_min..=x_max {
        for y in y_min..=y_max {
            if (x == x_min) || (x == x_max) || (y == y_min) || (y == y_max) {
                out.queue(cursor::MoveTo(x, y))?
                    .queue(style::PrintStyledContent("X".blue()))?;
            }
        }
    }
    out.queue(style::SetBackgroundColor(Blue))?
        .queue(style::SetForegroundColor(White))?
        .queue(cursor::MoveTo(x_min+3, y_min))?
        .queue(style::Print(&win.title))?
        .queue(style::ResetColor)?
    ;
    Ok(())
}

// draw a hollow rectangle between two points (corners)
fn queue_outline(out: &mut impl Write, rect: &Outline) -> io::Result<()> {
    let x_min = rect.start.x.min(rect.end.x);
    let x_max = rect.start.x.max(rect.end.x);
    let y_min = rect.start.y.min(rect.end.y);
    let y_max = rect.start.y.max(rect.end.y);
    for x in x_min..=x_max {
        for y in y_min..=y_max {
            if (x == x_min) || (x == x_max) || (y == y_min) || (y == y_max) {
                out.queue(cursor::MoveTo(x, y))?
                    .queue(style::PrintStyledContent("#".white()))?;
            }
        }
    }
    Ok(())
}

// draw line between two points (bresenham alg)
fn queue_line(out: &mut impl Write, line: &Line) -> io::Result<()> {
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
        out.queue(cursor::MoveTo(x as u16, y as u16))?
            .queue(style::PrintStyledContent("#".white()))?;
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
    Ok(())
}

pub fn get_term_size() -> (u16, u16) {
    terminal::size().unwrap_or((0, 0))
}
pub fn get_term_width() -> u16 {
    get_term_size().0
}
pub fn get_term_height() -> u16 {
    get_term_size().1
}

pub fn get_term_size_as_point() -> Point {
    let size = get_term_size();
    return Point {
        x: size.0,
        y: size.1,
    };
}
