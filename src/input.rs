use crossterm::{
    ExecutableCommand,
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseButton,
        MouseEventKind,
    },
    terminal,
};
use std::io::{self};
use std::time::Duration;

pub struct Input {
    pub mouse_x: u16,
    pub mouse_y: u16,
    pub left_mouse: bool,
    pub right_mouse: bool,
    pub should_exit: bool,
}

impl Input {
    pub fn new() -> Self {
        Self {
            mouse_x: 0,
            mouse_y: 0,
            left_mouse: false,
            right_mouse: false,
            should_exit: false,
        }
    }
    pub fn update(&mut self) -> io::Result<()> {
        while event::poll(Duration::ZERO)? {
            match event::read()? {
                Event::Mouse(mouse) => {
                    self.mouse_x = mouse.column;
                    self.mouse_y = mouse.row;
                    match mouse.kind {
                        MouseEventKind::Down(MouseButton::Left) => {
                            self.left_mouse = true;
                        }
                        MouseEventKind::Up(MouseButton::Left) => {
                            self.left_mouse = false;
                        }
                        MouseEventKind::Down(MouseButton::Right) => {
                            self.right_mouse = true;
                        }
                        MouseEventKind::Up(MouseButton::Right) => {
                            self.right_mouse = false;
                        }
                        _ => {}
                    }
                }
                Event::Key(key) => {
                    if key.kind == KeyEventKind::Press && key.code == KeyCode::Esc {
                        self.should_exit = true;
                    }
                }
                _ => {}
            }
        }
        return Ok(());
    }
}

pub fn init() -> io::Result<()> {
    terminal::enable_raw_mode()?;
    io::stdout().execute(EnableMouseCapture)?;
    return Ok(());
}

pub fn cleanup() -> io::Result<()> {
    let mut out = io::stdout();
    out.execute(DisableMouseCapture)?;
    terminal::disable_raw_mode()?;
    return Ok(());
}
