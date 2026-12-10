use std::io;
use std::thread;
use std::time::Duration;
use std::process::exit;
use std::str;
use terminal_size::{terminal_size, Height, Width};

mod render;
use render::*;

struct RenderObjects {
    pub wallpaper : Rect,
}
impl RenderObjects {
    pub fn new() -> Self {
        Self {
            wallpaper : Rect {
                start : Point { x:0, y:0 },
                end : Point { x:0, y:0 },
            },
        }
    }
}

pub fn launch() {
    let mut renderer = Renderer::new();
    let mut render_objects = RenderObjects::new();
    render::disable_line_wrap();
    render::enter_altscreen();
    render_loop(&mut renderer, &mut render_objects);
    println!("pee pee poo poo");
    render::exit_altscreen();
    render::enable_line_wrap();
}

fn render_loop(renderer : &mut Renderer, ro : &mut RenderObjects) -> io::Result<()> {
    let mut tick: u64 = 0;
    loop {
        if should_exit() {
            break;
        }
        let term_width = get_term_width();
        let term_height = get_term_height();
        ro.wallpaper.end.x = term_width;
        ro.wallpaper.end.y = term_height;

        renderer.push(RenderObj::Rect(ro.wallpaper));
        renderer.push(RenderObj::Text(Text {
            pos: Point { x: 2, y: 2 },
            string: String::from(""),
        }));

        renderer.update()?;
        renderer.clear();
        tick += 1;
        thread::sleep(Duration::from_millis(16));
    }
    Ok(())
}

fn should_exit() -> bool {
    return false;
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
