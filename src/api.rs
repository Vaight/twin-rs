use std::{
    io::Error,
    thread::{self, Thread},
};
use tiny_http::{
    Method::{self, Connect},
    Request, Server,
};

use crate::{render::Renderer, windows::WindowManager};

pub const API_ADDRESS: &str = "0.0.0.0:42069";

pub struct Api {}
impl Api {
    pub fn new() -> Self {
        Self {}
    }
    pub fn init(&mut self, renderer: Renderer, winman: WindowManager) {
        let svr = Server::http(API_ADDRESS).unwrap();
        let handle = thread::spawn(move || {
            let req = match svr.recv() {
                Ok(rq) => rq,
                Err(e) => {
                    println!("error: {}", e);
                    return;
                }
            };

            match req.method() {
                Method::Connect => {}
                Method::Put => {}
                Method::Post => {}
                Method::Patch => {}
                Method::Get => {}
                Method::Head => {}
                Method::Delete => {}
                _ => {}
            }
        });
        handle.join().unwrap();
    }
}

fn handle_error(e: Error) {}
