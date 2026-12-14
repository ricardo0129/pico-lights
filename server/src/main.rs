use crate::effects::{Color, UpdateInfo, color_wheel_transform};
use device_protocol::{ClientMessage, Command, ServerMessage};
use postcard;
use postcard::{from_bytes, to_stdvec};
use serde::Deserialize;
use serde_json;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use tracing::{debug, error, info};
pub mod effects;

#[derive(Clone)]
struct ServerState {
    is_on: bool,
}

fn main() {
    tracing_subscriber::fmt::init();
    info!("Starting");
    let node_listener = TcpListener::bind("0.0.0.0:4242").unwrap();
    let home_assistant_listener = TcpListener::bind("0.0.0.0:4243").unwrap();
    let server_state: Arc<Mutex<ServerState>> = Arc::new(Mutex::new(ServerState { is_on: false }));

    let value = server_state.clone();
    let node_handler_thread = thread::spawn(move || {
        let t = value.clone();
        for stream in node_listener.incoming() {
            match stream {
                Ok(stream) => {
                    let thread_server_state = Arc::clone(&t);
                    thread::spawn(move || {
                        node_handler(stream, thread_server_state);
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

fn node_handler(mut stream: std::net::TcpStream, server_state: Arc<Mutex<ServerState>>) {
    info!("Recieved connection");
    //TODO abstract message decoding to actually read more than once from client
    let mut buffer: [u8; 64] = [0; 64];
    stream.read(&mut buffer).unwrap();
    let trimmed = match buffer.iter().rposition(|&x| x != 0) {
        Some(i) => &buffer[..=i],
        None => &[],
    };
    let client_message: ClientMessage = from_bytes(&trimmed).unwrap();
    info!("{:?}", client_message);
    let led_count = match client_message {
        ClientMessage::Connected { led_count } => led_count,
        _ => 0,
    };

    let mut update_info = UpdateInfo { tick: 0 };
    let mut colors: Vec<Color> = vec![Color::default(); led_count as usize];

    loop {
        let is_on = {
            let state = server_state.lock().unwrap();
            state.is_on
        };
        if is_on {
            info!("is on");
            // TODO update only on state change on -> off or device connection update
            let server_message = ServerMessage::Execute {
                id: rand::random(),
                command: Command::TurnOn,
            };
            let encoded: Vec<u8> = to_stdvec(&server_message).unwrap();
            debug!("sending: {} buffer: {:?}", encoded.len(), encoded);
            stream.write_all(&encoded).unwrap();

            color_wheel_transform(&mut colors, &update_info);

            for (i, color) in colors.iter().enumerate() {
                let server_message = ServerMessage::Execute {
                    id: rand::random(),
                    command: Command::SetLed {
                        position: i as u16,
                        r: color.r,
                        g: color.g,
                        b: color.b,
                    },
                };
                let encoded: Vec<u8> = to_stdvec(&server_message).unwrap();
                debug!("sending: {} buffer: {:?}", encoded.len(), encoded);
                stream.write_all(&encoded).unwrap();
            }
            let server_message = ServerMessage::Execute {
                id: rand::random(),
                command: Command::Update,
            };
            let encoded: Vec<u8> = to_stdvec(&server_message).unwrap();
            stream.write_all(&encoded).unwrap();

            update_info.tick = update_info.tick.wrapping_add(1);
        } else {
            let server_message = ServerMessage::Execute {
                id: rand::random(),
                command: Command::TurnOff,
            };
            let encoded: Vec<u8> = to_stdvec(&server_message).unwrap();
            stream.write_all(&encoded).unwrap();
        }
        std::thread::sleep(std::time::Duration::from_millis(75));
    }
}
