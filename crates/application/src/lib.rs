#![no_std]
use core::future::Future;
use defmt::{debug, info};
use embedded_io_async::{Read, Write};
use protocol::{ClientMessage, Command, ServerMessage};
use stream_helpers::connection::Connection;

enum State {
    Connected,
    AwaitingHandshake,
    Ready,
    AwaitingResponse,
    Closed,
}

pub trait CommandSink {
    fn send(&self, command: Command) -> impl Future<Output = ()>;
}

pub async fn client_protocol<const N: usize, T: Read + Write, S: CommandSink>(
    mut connection: Connection<N, T>,
    channel: S,
) {
    info!("Starting client protocol");
    let mut state: State = State::Connected;
    loop {
        state = match state {
            State::Connected => {
                info!("Connected");
                // TODO dynamic led count
                let client_message = ClientMessage::Connected { led_count: 100 };
                connection.write_frame(&client_message).await.unwrap();
                State::AwaitingHandshake
            }
            State::AwaitingHandshake => State::Ready,
            State::Ready => State::AwaitingResponse,
            State::AwaitingResponse => {
                if let Ok(Some(message)) = connection.read_frame().await {
                    match message {
                        ServerMessage::Execute { id, command } => {
                            debug!("Executing command id: {}", id);
                            channel.send(command).await;
                        }
                    }
                    State::Ready
                } else {
                    State::Closed
                }
            }
            State::Closed => break,
        };
    }
}
