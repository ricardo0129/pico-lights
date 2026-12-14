#![no_std]
use core::future::Future;
use device_buffer::ByteBuffer;
use device_protocol::{ClientMessage, Command, ServerMessage};
use embedded_io_async::{Read, Write};
use log::{debug, error, info};
use postcard::heapless_v0_9::{heapless::Vec, to_vec};
use postcard::take_from_bytes;
use serde::de::DeserializeOwned;

enum State {
    Connected,
    AwaitingHandshake,
    Ready,
    AwaitingResponse,
    Closed,
}

const PAYLOAD_SIZE: usize = 32;

pub enum CodedError {
    DecodeError,
}

pub fn decode<'a, M: DeserializeOwned, const N: usize>(
    buffer: &'a mut ByteBuffer<N>,
) -> Result<Option<M>, CodedError> {
    let (message, bytes_read) = match take_from_bytes::<M>(buffer.read_buffer()) {
        Ok((message, left_over_slice)) => (message, buffer.len() - left_over_slice.len()),
        //TODO only return None on partial reads
        Err(_) => return Ok(None),
    };
    debug!("consume {} buffer bytes", bytes_read);
    buffer.read_offset(bytes_read);
    Ok(Some(message))
}
pub trait CommandSink {
    fn send(&mut self, command: Command) -> impl Future<Output = ()>;
}

// TODO better name
pub async fn protocol_loop<const N: usize, T: Read + Write, S: CommandSink>(
    mut byte_buffer: ByteBuffer<N>,
    mut byte_stream: T,
    mut channel: S,
) {
    let mut state: State = State::Connected;
    loop {
        state = match state {
            State::Connected => {
                info!("Connected");
                // TODO dynamic led count and decouple from tcp client
                let client_message = ClientMessage::Connected { led_count: 100 };
                let encoded: Vec<u8, PAYLOAD_SIZE> = to_vec(&client_message).unwrap();
                byte_stream.write_all(&encoded).await.unwrap();
                State::AwaitingHandshake
            }
            State::AwaitingHandshake => State::Ready,
            State::Ready => State::AwaitingResponse,
            State::AwaitingResponse => match byte_stream.read(byte_buffer.write_buffer()).await {
                Ok(0) => {
                    info!("Server closed connection");
                    State::Closed
                }
                Ok(n) => {
                    debug!("read {} bytes from tcp", n);
                    byte_buffer.write_offset(n);
                    State::Ready
                }
                Err(_e) => {
                    error!("Unable to read from socket");
                    State::Closed
                }
            },
            State::Closed => break,
        };

        loop {
            let message: ServerMessage = match decode(&mut byte_buffer) {
                Ok(Some(m)) => m,
                //TODO error handling
                _ => break,
            };
            //TODO wire up processing
            match message {
                ServerMessage::Execute { id, command } => {
                    debug!("Executing command id: {}", id);
                    channel.send(command).await;
                }
            }
        }
    }
}
