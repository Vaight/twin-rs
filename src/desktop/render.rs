// for rendering, the origin (0,0) is located at the top left.

use std::io::{self, Write};
use terminal_size::{terminal_size, Height, Width};

pub struct Point { // point at pos x, y
    pub x : u16,
    pub y : u16,
}

pub struct Line { // line from start point to end point
    pub start : Point,
    pub end : Point,
}

pub struct Rect { // rectangle from start point to end point
    pub start : Point,
    pub end : Point,
}

pub struct Outline { // hollow rectangle from start point to end point
    pub start : Point,
    pub end : Point,
}

pub struct Text { // text at a point
    pub pos : Point,
    pub string : String,
}

pub enum RenderObj {
    Point(Point),
    Line(Line),
    Rect(Rect),
    Outline(Outline),
    Text(Text),
}

pub struct Renderer {
    pipeline: Vec<RenderObj>, // fat list of objects. implicitly objects later in the list get drawn on top.
    pub wallpaper : Rect,
}

impl Renderer { // renderer implementation

    pub fn new() -> Self { // initializer
        Self {
            wallpaper: Rect {
                start: Point {x:0, y:0},
                end: Point {x:0, y:0},
            },
            pipeline: Vec::new(),
        }
    }

    pub fn push(&mut self, render_obj: RenderObj) { // add obj to list
        self.pipeline.push(render_obj);
    }

    pub fn clear(&mut self) { // clear list
        self.pipeline.clear();
    }

    pub fn update(&self) -> io::Result<()> { // draw objects in list
        let mut out = io::BufWriter::new(io::stdout().lock());
        write!(out, "\x1B[2J\x1B[H")?;
        render_rect(&mut out, &self.wallpaper)?;
        for render_obj in &self.pipeline {
            match render_obj {
                RenderObj::Point(p) => render_point(&mut out, p)?,
                RenderObj::Line(l) => render_line(&mut out, l)?,
                RenderObj::Rect(r) => render_rect(&mut out, r)?,
                RenderObj::Outline(o) => render_outline(&mut out, o)?,
                RenderObj::Text(t) => render_text(&mut out, t)?,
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

// move cursor using escape sequence. replace this l8r with something less rancid.
fn move_cursor(out: &mut impl Write, x: u16, y: u16) -> io::Result<()> {
    write!(out, "\x1B[{};{}H", u32::from(y)+1, u32::from(x)+1)
}

// draw a white square using escape color sequences. replace this l8r to add color support.
fn print_squares(out: &mut impl Write, len: u32) -> io::Result<()> {
    for _i in 0..len {
        write!(out, "\x1B[47m ")?;
    }
    write!(out, "\x1B[0m")?;
    Ok(())
}

// draw a singular point
fn render_point(out: &mut impl Write, p: &Point) -> io::Result<()> {
    move_cursor(out, p.x, p.y)?;
    print_squares(out, 1)
}

// draw text at a point
fn render_text(out: &mut impl Write, t: &Text) -> io::Result<()> {
    move_cursor(out, t.pos.x, t.pos.y)?;
    write!(out, "{}", t.string)
}

// draw a rectange between two points (corners)
fn render_rect(out: &mut impl Write, rect: &Rect) -> io::Result<()> {
    let x_min = rect.start.x.min(rect.end.x);
    let x_max = rect.start.x.max(rect.end.x);
    let y_min = rect.start.y.min(rect.end.y);
    let y_max = rect.start.y.max(rect.end.y);
    let width = u32::from(x_max - x_min) + 1;
    for y in y_min..=y_max {
        move_cursor(out, x_min, y)?;
        print_squares(out, width)?;
    }
    Ok(())
}

// draw a hollow rectangle between two points (corners)
fn render_outline(out: &mut impl Write, rect: &Outline) -> io::Result<()> {
    let x_min = rect.start.x.min(rect.end.x);
    let x_max = rect.start.x.max(rect.end.x);
    let y_min = rect.start.y.min(rect.end.y);
    let y_max = rect.start.y.max(rect.end.y);
    let width = u32::from(x_max-x_min)+1;
    move_cursor(out, x_min, y_min)?;
    print_squares(out, width)?;
    for y in (y_min+1)..=(y_max-1) {
        move_cursor(out, x_min, y)?;
        print_squares(out, 1)?;
        move_cursor(out, x_max, y)?;
        print_squares(out, 1)?;
    }
    move_cursor(out, x_max-(width as u16)+1, y_max)?;
    print_squares(out, width)?;
    Ok(())
}

// draw line between two points (bresenham alg)
fn render_line(out: &mut impl Write, line: &Line) -> io::Result<()> {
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
        render_point(out, &Point {
            x: x as u16,
            y: y as u16,
        })?;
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
    match terminal_size() {
        Some((Width(w), Height(h))) => {
            (w, h)
        },
        None => {
            (0, 0)
        }
    }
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
        y: size.1
    }
}