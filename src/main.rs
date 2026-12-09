use std::process::exit;
use std::str;
use terminal_size::{terminal_size, Height, Width};

fn main() {
    let width : u16 = get_term_width();
    let height : u16 = get_term_height();
    println!("terminal: w={width} h={height}")
}

fn get_term_width() -> u16 {
    let size = terminal_size();
    if let Some((Width(w), Height(_h))) = size {
        return w;
    }
    exit_w_error(420, "unable to get terminal width.");
    return 0;
}
fn get_term_height() -> u16 {
    let size = terminal_size();
    if let Some((Width(_w), Height(h))) = size {
        return h;
    }
    exit_w_error(420, "unable to get terminal height.");
    return 0;
}

fn exit_w_error(code : i32, msg : &str) {
    println!("ERROR: {msg}");
    println!("code: {code}");
    exit(code);
}