pub mod protocol;
use serde::Deserialize;
use serde_json;
use std::io::Read;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use tracing::{error, info};
pub mod effects;
use crate::protocol::ServerState;
use crate::protocol::server_protocol;

fn main() {
    tracing_subscriber::fmt::init();
    info!("Starting");
    let node_listener = TcpListener::bind("0.0.0.0:4242").unwrap();
    let home_assistant_listener = TcpListener::bind("0.0.0.0:4243").unwrap();
    let server_state: Arc<Mutex<ServerState>> = Arc::new(Mutex::new(ServerState::new()));

    let value = server_state.clone();
    let node_handler_thread = thread::spawn(move || {
        let t = value.clone();
        for stream in node_listener.incoming() {
            match stream {
                Ok(stream) => {
                    let thread_server_state = Arc::clone(&t);
                    thread::spawn(move || {
                        server_protocol(stream, thread_server_state);
                    });
                }
                Err(e) => error!("failed: {}", e),
            }
        }
    });

    let value = server_state.clone();
    let home_assistant_handler_thread = thread::spawn(move || {
        let t = value.clone();
        for stream in home_assistant_listener.incoming() {
            match stream {
                Ok(stream) => {
                    let thread_server_state = t.clone();
                    thread::spawn(move || {
                        home_assistant_handler(stream, thread_server_state);
                    });
                }
                Err(e) => error!("failed: {}", e),
            }
        }
    });
    node_handler_thread.join().unwrap();
    home_assistant_handler_thread.join().unwrap();
}

#[derive(Debug, Deserialize)]
enum HomeAssistantMessage {
    TurnOn,
    TurnOff,
}

fn home_assistant_handler(mut stream: std::net::TcpStream, server_state: Arc<Mutex<ServerState>>) {
    info!("Client Connected");
    let mut buffer: [u8; 64] = [0; 64];
    loop {
        let message = match stream.read(&mut buffer) {
            Ok(0) => {
                info!("Client Disconnected");
                return;
            }
            Ok(n) => {
                info!("read {} bytes", n);
                let trimmed = match buffer.iter().rposition(|&x| x != 0) {
                    Some(i) => &buffer[..=i],
                    None => &[],
                };
                let message: HomeAssistantMessage = serde_json::from_slice(trimmed).unwrap();
                message
            }
            Err(e) => {
                error!("{}", e);
                return;
            }
        };
        let mut state = server_state.lock().unwrap();
        match message {
            HomeAssistantMessage::TurnOn => {
                state.is_on = true;
            }
            HomeAssistantMessage::TurnOff => {
                state.is_on = false;
            }
        }
    }
}
