use device_protocol::{ClientMessage, Command, ServerMessage};
use postcard;
use postcard::{from_bytes, to_stdvec};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use tracing::info;

fn main() {
    tracing_subscriber::fmt::init();
    info!("Starting");
    let node_listener = TcpListener::bind("0.0.0.0:55555").unwrap();
    let home_assistant_listener = TcpListener::bind("0.0.0.0:4243").unwrap();

    let node_handler_thread = thread::spawn(move || {
        for stream in node_listener.incoming() {
            match stream {
                Ok(stream) => {
                    thread::spawn(move || {
                        node_handler(stream);
                    });
                }
                Err(e) => eprintln!("failed: {}", e),
            }
        }
    });

    let home_assistant_handler_thread = thread::spawn(move || {
        for stream in home_assistant_listener.incoming() {
            match stream {
                Ok(stream) => {
                    thread::spawn(move || {
                        home_assistant_handler(stream);
                    });
                }
                Err(e) => eprintln!("failed: {}", e),
            }
        }
    });
    node_handler_thread.join().unwrap();
    home_assistant_handler_thread.join().unwrap();
}

fn home_assistant_handler(mut stream: std::net::TcpStream) {
    let mut buffer: [u8; 1] = [0; 1];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => {
                println!("Client disconnected");
                break;
            }
            Ok(n) => {
                println!("Read {} bytes: {:?}", n, buffer);
                let new_state = buffer[0] as i32;
                println!("Setting state to {}", new_state);
            }
            Err(e) => {
                eprintln!("Error reading from stream: {}", e);
                break;
            }
        }
    }
}

fn node_handler(mut stream: std::net::TcpStream) {
    info!("Recieved connection");
    let mut buffer: [u8; 64] = [0; 64];
    stream.read(&mut buffer).unwrap();
    let client_message: ClientMessage = from_bytes(&buffer).unwrap();
    info!("{:?}", client_message);
    let led_count = match client_message {
        ClientMessage::Connected { led_count } => led_count,
        _ => 0,
    };

    loop {
        for i in 0..led_count {
            let server_message = ServerMessage::Execute {
                //TODO generate command ids
                id: 12,
                command: Command::SetLed {
                    id: i as u8,
                    //TODO add some dynamic patterns
                    r: 12,
                    g: 111,
                    b: 1,
                },
            };
            let encoded: Vec<u8> = to_stdvec(&server_message).unwrap();
            info!("{}", encoded.len());
            stream.write_all(&encoded).unwrap();
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
