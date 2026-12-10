mod input;
mod linebuffer;
mod render;

use input::Input;
use render::*;

use std::io;
use std::thread;
use std::time::{Duration, Instant};

use crate::linebuffer::ColorRGB;

const TARGET_FPS: u32 = 60;

fn render_loop(renderer: &mut Renderer, inp: &mut Input) -> io::Result<()> {
    let frame_duration = Duration::from_secs(1) / TARGET_FPS;
    let mut tick: u64 = 0;
    loop {
        let start = Instant::now();
        inp.update()?;
        if inp.should_exit {
            break;
        }
        renderer.clear();
        renderer.push(RenderObj::Window(Window {
            outline: Outline {
                start: Point { x: 6, y: 4 },
                end: Point {
                    x: inp.mouse_x,
                    y: inp.mouse_y,
                },
                color: ColorRGB::WHITE,
                bg_color: ColorRGB::new(100, 100, 100),
            },
            title: String::from(" poopy fart "),
            color: ColorRGB::new(0, 255, 0),
            bg_color: ColorRGB::new(100, 100, 100),
        }));
        renderer.update()?;
        thread::sleep(frame_duration.saturating_sub(start.elapsed()));
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let mut renderer = Renderer::new();
    let mut inp = Input::new();
    input::init();
    render::initialize()?;
    let result = render_loop(&mut renderer, &mut inp);
    input::cleanup()?;
    render::cleanup()?;
    return result;
}
