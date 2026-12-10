use crate::windows::{WindowManager, WindowPoint};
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
use uuid::Uuid;

const MIN_WINDOW_WIDTH: u16 = 12;
const MIN_WINDOW_HEIGHT: u16 = 3;

enum DragMode {
    Move { offset_x: u16, offset_y: u16 },
    Resize,
}

struct WindowDrag {
    uuid: Uuid,
    mode: DragMode,
}

pub struct Input {
    pub mouse_x: u16,
    pub mouse_y: u16,
    pub left_mouse: bool,
    pub right_mouse: bool,
    pub should_exit: bool,
    window_drag: Option<WindowDrag>,
}

impl Input {
    pub fn new() -> Self {
        Self {
            mouse_x: 0,
            mouse_y: 0,
            left_mouse: false,
            right_mouse: false,
            should_exit: false,
            window_drag: None,
        }
    }
    fn handle_window_drag(&mut self, manager: &mut WindowManager, kind: MouseEventKind) {
        match kind {
            MouseEventKind::Down(MouseButton::Left) => {
                self.window_drag = None;
                let uuid = manager.get_window_at(self.mouse_x, self.mouse_y);
                if uuid == Uuid::max() {
                    return;
                }
                let window = manager.get_window_by_uuid(uuid);
                if window.win_uuid == Uuid::max() || window.width == 0 || window.height == 0 {
                    return;
                }
                let relative_x = self.mouse_x - window.position.x;
                let relative_y = self.mouse_y - window.position.y;
                if relative_x == window.width && relative_y == window.height {
                    self.window_drag = Some(WindowDrag {
                        uuid,
                        mode: DragMode::Resize,
                    });
                } else if relative_y == 0 {
                    self.window_drag = Some(WindowDrag {
                        uuid,
                        mode: DragMode::Move {
                            offset_x: relative_x,
                            offset_y: relative_y,
                        },
                    });
                }
                manager.bring_to_front(uuid);
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                let Some(drag) = &self.window_drag else {
                    return;
                };
                let window = manager.get_window_by_uuid(drag.uuid);
                if window.win_uuid == Uuid::max() {
                    self.window_drag = None;
                    return;
                }
                let Ok((term_width, term_height)) = terminal::size() else {
                    return;
                };
                let desktop_height = term_height.saturating_sub(1);
                match drag.mode {
                    DragMode::Move { offset_x, offset_y } => {
                        let max_x = term_width.saturating_sub(window.width);
                        let max_y = desktop_height.saturating_sub(window.height);
                        let x = self.mouse_x.saturating_sub(offset_x).min(max_x);
                        let y = self.mouse_y.saturating_sub(offset_y).min(max_y);
                        manager.move_window(drag.uuid, WindowPoint { x, y });
                    }
                    DragMode::Resize => {
                        let max_width = term_width.saturating_sub(window.position.x);
                        let max_height = desktop_height.saturating_sub(window.position.y);

                        let width = self
                            .mouse_x
                            .saturating_sub(window.position.x)
                            .max(MIN_WINDOW_WIDTH)
                            .min(max_width);
                        let height = self
                            .mouse_y
                            .saturating_sub(window.position.y)
                            .max(MIN_WINDOW_HEIGHT)
                            .min(max_height);
                        manager.resize_window(drag.uuid, width, height);
                    }
                }
            }
            MouseEventKind::Up(MouseButton::Left) => {
                self.window_drag = None;
            }
            _ => {}
        }
    }
    pub fn update(&mut self, manager: &mut WindowManager) -> io::Result<()> {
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
                    self.handle_window_drag(manager, mouse.kind);
                }
                Event::Key(key) => {
                    if key.kind == KeyEventKind::Press && key.code == KeyCode::Esc {
                        self.should_exit = true;
                    }
                }
                _ => {}
            }
        }
        Ok(())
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
