use std::process::exit;
use std::str;
use terminal_size::{terminal_size, Height, Width};

mod render;
use render::*;

fn main() {
    let width : u16 = get_term_width();
    let height : u16 = get_term_height();
    println!("terminal: w={width} h={height}");
    // test code remove l8r
    let mut renderer = Renderer::new();
    renderer.push(RenderObj::Rect(Rect {
        start: Point { x: 1, y: 1 },
        end: Point { x: 10, y: 6 },
    }));
    renderer.push(RenderObj::Outline(Outline {
        start: Point { x: 12, y: 1 },
        end: Point { x: 21, y: 6 },
    }));
    renderer.push(RenderObj::Line(Line {
        start: Point { x: 23, y: 1 },
        end: Point { x: 28, y: 6 },
    }));
    renderer.push(RenderObj::Line(Line {
        start: Point { x: 28, y: 6 },
        end: Point { x: 33, y: 1 },
    }));
    renderer.push(RenderObj::Text(
        Point { x: 2, y: 2 },
        String::from("rect"),
    ));
    renderer.push(RenderObj::Text(
        Point { x: 13, y: 2 },
        String::from("outline"),
    ));
    renderer.push(RenderObj::Text(
        Point { x: 1, y: 8 },
        String::from("funny little rendering demo"),
    ));
    renderer.update();
}

fn get_term_size() -> (u16, u16) {
    match terminal_size() {
        Some((Width(w), Height(h))) => {
            log("fetched terminal size");
            (w, h)
        },
        None => {
            exit_w_error(420, "unable to get terminal size.");
            (0, 0)
        }
    }
}
fn get_term_width() -> u16 {
    get_term_size().0
}
fn get_term_height() -> u16 {
    get_term_size().1
}

fn log(msg : &str) {
    println!("LOG: {msg}");
}
fn exit_w_error(code : i32, msg : &str) {
    println!("ERROR: {msg}");
    println!("code: {code}");
    exit(code);
}
