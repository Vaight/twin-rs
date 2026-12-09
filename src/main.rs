use std::process::exit;
use std::str;
use terminal_size::{terminal_size, Height, Width};

fn main() {
    let width : u16 = get_term_width();
    let height : u16 = get_term_height();
    println!("terminal: w={width} h={height}")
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
