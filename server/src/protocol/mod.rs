use crate::effects::{Color, UpdateInfo, color_wheel_transform};
use postcard::{from_bytes, to_stdvec};
use protocol::{ClientMessage, Command, ServerMessage};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use tracing::{debug, info};
use uuid::Uuid;

#[derive(Clone)]
pub struct ServerState {
    pub version: u32,
    pub is_on: bool,
}

impl ServerState {
    pub fn new() -> Self {
        Self {
            version: 0,
            is_on: true,
        }
    }
}

enum ConnectionState {
    Connected,
    SendingCommand,
    WaitingResponse,
    #[allow(dead_code)]
    Closed,
}

pub fn server_protocol<T: Read + Write>(mut byte_stream: T, server_state: Arc<Mutex<ServerState>>) {
    let session_id = Uuid::new_v4();
    info!("Received Connection {}", session_id);
    let mut connection_state = ConnectionState::Connected;
    let mut update_info = UpdateInfo { tick: 0 };
    let mut colors: Vec<Color> = vec![];
    let mut server_state_version: Option<u32> = None;

    loop {
        connection_state = match connection_state {
            ConnectionState::Connected => {
                let mut buffer: [u8; 64] = [0; 64];
                debug!("Waiting for client response");
                let bytes_read = byte_stream.read(&mut buffer).unwrap();
                debug!("Read {:?}", &buffer[..bytes_read]);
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
                colors.resize(led_count as usize, Color::default());

                ConnectionState::SendingCommand
            }
            ConnectionState::SendingCommand => {
                let current_state = server_state.lock().unwrap().clone();
                let current_version = current_state.version;
                if server_state_version.is_none_or(|x| x != current_version) {
                    let server_message = ServerMessage::Execute {
                        id: rand::random(),
                        command: if current_state.is_on {
                            Command::TurnOn
                        } else {
                            Command::TurnOff
                        },
                    };
                    let encoded: Vec<u8> = to_stdvec(&server_message).unwrap();
                    debug!("sending: {} buffer: {:?}", encoded.len(), encoded);
                    byte_stream.write_all(&encoded).unwrap();
                    server_state_version = Some(current_version);
                }
                if current_state.is_on {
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
                        byte_stream.write_all(&encoded).unwrap();
                    }
                    let server_message = ServerMessage::Execute {
                        id: rand::random(),
                        command: Command::Update,
                    };
                    let encoded: Vec<u8> = to_stdvec(&server_message).unwrap();
                    byte_stream.write_all(&encoded).unwrap();
                }
                ConnectionState::WaitingResponse
            }
            ConnectionState::WaitingResponse => ConnectionState::SendingCommand,
            ConnectionState::Closed => {
                info!("Connection Closing");
                break;
            }
        };
        color_wheel_transform(&mut colors, &update_info);
        update_info.tick = update_info.tick.wrapping_add(1);
        //TODO Remove need
        std::thread::sleep(std::time::Duration::from_millis(75));
    }
}
