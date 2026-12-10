use std::thread;
use tiny_http::{Header, Method, Response, Server};

pub const API_ADDRESS: &str = "0.0.0.0:42069";

pub struct Api {}

impl Api {
    pub fn new() -> Self {
        Self {}
    }

    pub fn init(&mut self) {
        let svr = Server::http(API_ADDRESS).unwrap();

        thread::spawn(move || {
            for req in svr.incoming_requests() {
                let response = match req.method() {
                    Method::Get => match req.url() {
                        "/api/status" => {
                            Response::from_string(r#"{"status":"online"}"#)
                                .with_status_code(200)
                                .with_header(
                                    Header::from_bytes("Content-Type", "application/json").unwrap(),
                                )
                        }
                        _ => Response::from_string("Not Found").with_status_code(404),
                    },
                    _ => Response::from_string("Method Not Allowed").with_status_code(405),
                };

                if let Err(e) = req.respond(response) {
                    eprintln!("API error: {}", e);
                }
            }
        });
    }
}
