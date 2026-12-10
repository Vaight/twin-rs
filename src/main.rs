mod api;
mod input;
mod linebuffer;
mod render;
mod windows;

use input::Input;
use render::*;

use std::io;
use std::thread;
use std::time::{Duration, Instant};

use crate::api::Api;
use crate::linebuffer::ColorRGB;
use crate::windows::WindowGroup;
use crate::windows::WindowManager;
use crate::windows::WindowPoint;

const TARGET_FPS: u32 = 60;

fn render_loop(
    renderer: &mut Renderer,
    inp: &mut Input,
    winman: &mut WindowManager,
) -> io::Result<()> {
    let frame_duration = Duration::from_secs(1) / TARGET_FPS;
    let mut tick: u64 = 0;
    loop {
        let start = Instant::now();
        inp.update(winman)?;
        if inp.should_exit {
            break;
        }
        renderer.clear();

        for win in winman.get_windows() {
            renderer.push(RenderObj::Window(Window {
                outline: Outline {
                    start: Point {
                        x: win.position.x,
                        y: win.position.y,
                    },
                    end: Point {
                        x: win.position.x + win.width,
                        y: win.position.y + win.height,
                    },
                    color: winman.get_group_by_uuid(win.group_uuid).border_fg,
                    bg_color: winman.get_group_by_uuid(win.group_uuid).border_bg,
                },
                title: winman
                    .get_group_by_uuid(win.group_uuid)
                    .display_name
                    .to_string(),
                color: winman.get_group_by_uuid(win.group_uuid).title_fg,
                bg_color: winman.get_group_by_uuid(win.group_uuid).title_bg,
                fill_color: winman.get_group_by_uuid(win.group_uuid).fill_color,
            }));
        }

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

        tick += 1;
        renderer.tickref = tick;

        thread::sleep(frame_duration.saturating_sub(start.elapsed()));
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut renderer = Renderer::new();
    let mut inp = Input::new();
    let mut winman = WindowManager::new();
    let mut api = Api::new(); //also launches api
    input::init();
    api.init();
    let wg_test = winman.create_group(WindowGroup {
        display_name: " TestWindow ".to_string(),
        border_fg: ColorRGB {
            r: 255,
            g: 255,
            b: 255,
        },
        border_bg: ColorRGB {
            r: 50,
            g: 50,
            b: 50,
        },
        title_fg: ColorRGB { r: 0, g: 255, b: 0 },
        title_bg: ColorRGB { r: 0, g: 75, b: 0 },
        fill_color: ColorRGB { r: 0, g: 20, b: 0 },
    });
    winman.create_window(WindowPoint { x: 2, y: 2 }, 40, 15, wg_test);
    winman.create_window(WindowPoint { x: 6, y: 6 }, 30, 15, wg_test);
    render::initialize()?;
    let result = render_loop(&mut renderer, &mut inp, &mut winman);
    input::cleanup()?;
    render::cleanup()?;
    return result;
}
