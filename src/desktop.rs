use std::io;
use std::thread;
use std::time::Duration;

mod render;
use render::*;

pub fn launch() {
    let mut renderer = Renderer::new();
    render::disable_line_wrap();
    render::enter_altscreen();
    render_loop(&mut renderer);
    println!("pee pee poo poo");
    render::exit_altscreen();
    render::enable_line_wrap();
}

fn render_loop(renderer: &mut Renderer) -> io::Result<()> {
    let mut tick: u64 = 0;
    loop {
        if should_exit() {
            break;
        }
        let screen_corner = render::get_term_size_as_point();
        renderer.wallpaper.end = screen_corner;
        renderer.update()?;
        tick += 1;

        thread::sleep(Duration::from_millis(16));
    }
    Ok(())
}

fn should_exit() -> bool {
    return false;
}
