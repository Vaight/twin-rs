mod linebuffer;
mod render;

use render::*;
use std::io;
use std::thread;
use std::time::{Duration, Instant};

const TARGET_FPS: u32 = 60;

fn render_loop(renderer: &mut Renderer) -> io::Result<()> {
    let frame_duration = Duration::from_secs(1) / TARGET_FPS;
    let mut tick: u64 = 0;
    loop {
        let start = Instant::now();
        let (width, height) = get_term_size();
        renderer.wallpaper.end = Point {
            x: width.saturating_sub(1),
            y: height.saturating_sub(1),
        };
        renderer.clear();
        renderer.push(RenderObj::Text(Text {
            pos: Point { x: 2, y: 2 },
            string: format!("Tick: {}", tick),
        }));
        renderer.push(RenderObj::Rect(Rect {
            start: Point { x: 2, y: 4 },
            end: Point { x: 12, y: 8 },
        }));
        renderer.push(RenderObj::Line(Line {
            start: Point { x: 15, y: 4 },
            end: Point { x: 25, y: 8 },
        }));
        renderer.update()?;
        tick += 1;
        if tick >= 600 {
            break;
        }
        thread::sleep(frame_duration.saturating_sub(start.elapsed()));
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let mut renderer = Renderer::new();
    render::initialize()?;
    let result = render_loop(&mut renderer);
    render::cleanup()?;
    return result;
}
