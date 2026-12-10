mod input;
mod linebuffer;
mod render;
mod windows;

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
        renderer.push(RenderObj::Point(Point {
            x: inp.mouse_x,
            y: inp.mouse_y,
        }));
        let tmpx = inp.mouse_x;
        let tmpy = inp.mouse_y;
        renderer.push(RenderObj::Text(Text {
            pos: Point {
                x: inp.mouse_x + 2,
                y: inp.mouse_y,
            },
            string: String::from(format!("x={tmpx}")),
            color: ColorRGB::WHITE,
            bg_color: ColorRGB::BLACK,
        }));
        renderer.push(RenderObj::Text(Text {
            pos: Point {
                x: inp.mouse_x + 2,
                y: inp.mouse_y + 1,
            },
            string: String::from(format!("y={tmpy}")),
            color: ColorRGB::WHITE,
            bg_color: ColorRGB::BLACK,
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
