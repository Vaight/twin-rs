use crate::safestates::SharedState;
use serde::Serialize;
use serde_json::json;
use std::{io::Cursor, thread};
use tiny_http::{Header, Method, Request, Response, Server};

pub const API_ADDRESS: &str = "0.0.0.0:42069";

pub struct Api {}
impl Api {
    pub fn new() -> Self {
        Self {}
    }
    pub fn init(&mut self, state: SharedState) {
        let svr = Server::http(API_ADDRESS).unwrap();
        thread::spawn(move || {
            for mut req in svr.incoming_requests() {
                let response = Self::route(&mut req, &state);
                if let Err(e) = req.respond(response) {
                    eprintln!("API error: {}", e);
                }
            }
        });
    }
    fn route(req: &mut Request, state: &SharedState) -> Response<Cursor<Vec<u8>>> {
        let path = req.url().split('?').next().unwrap_or("/");
        let path = path.trim_end_matches('/');
        match (req.method(), path) {
            (Method::Get, "/api/status") => Self::get_status(),
            (Method::Get, "/api/tick") => Self::get_tick(state),
            (Method::Get, "/api/winct") => Self::get_winct(state),
            (Method::Get, _) => Self::error(404, "not found"),
            _ => Self::error(405, "denied"),
        }
    }
    fn get_status() -> Response<Cursor<Vec<u8>>> {
        Self::json(
            200,
            json!({
                "status": "online"
            }),
        )
    }
    fn get_tick(state: &SharedState) -> Response<Cursor<Vec<u8>>> {
        let tick = state.renderer.lock().unwrap().tickref;
        Self::json(
            200,
            json!({
                "tick": tick
            }),
        )
    }
    fn get_winct(state: &SharedState) -> Response<Cursor<Vec<u8>>> {
        let count = state.winman.lock().unwrap().get_windows().len();
        Self::json(
            200,
            json!({
                "count": count
            }),
        )
    }
    fn json<T: Serialize>(status: u16, body: T) -> Response<Cursor<Vec<u8>>> {
        let (status, data) = match serde_json::to_vec(&body) {
            Ok(data) => (status, data),
            Err(e) => {
                eprintln!("json error {}", e);
                (500, br#"{"error":"internal server error"}"#.to_vec())
            }
        };
        Response::from_data(data)
            .with_status_code(status)
            .with_header(Header::from_bytes("Content-Type", "application/json").unwrap())
    }
    fn error(status: u16, message: &str) -> Response<Cursor<Vec<u8>>> {
        Self::json(
            status,
            json!({
                "error": message
            }),
        )
    }
}
