use crate::SHARED_CHANNEL;
use crate::network::TcpInfo;
use core::str::FromStr;
use defmt::*;
use defmt_rtt as _;
use device_buffer::FixedBuffer;
use device_protocol::{ClientMessage, ServerMessage};
use embassy_net::Stack;
use embassy_net::tcp::TcpSocket;
use embassy_net::{IpAddress, IpEndpoint};
use embedded_io_async::Write;
use panic_probe as _;
use postcard::heapless_v0_9::{heapless::Vec, to_vec};
use postcard::take_from_bytes;

const TCP_BUFFER_SIZE: usize = 4096;
//TODO make payload size dynamic
const PAYLOAD_SIZE: usize = 32;

#[embassy_executor::task]
pub async fn tcp_client_task(stack: Stack<'static>, tcp_info: TcpInfo<'static>) {
    let channel_sender = SHARED_CHANNEL.sender();
    let mut rx_buffer = [0; TCP_BUFFER_SIZE];
    let mut tx_buffer = [0; TCP_BUFFER_SIZE];

    let mut fixed_buffer: FixedBuffer<PAYLOAD_SIZE, u8> = FixedBuffer::new();

    let mut listener = TcpSocket::new(stack, &mut rx_buffer, &mut tx_buffer);
    let server = IpEndpoint::new(
        IpAddress::from_str(tcp_info.server_address).unwrap(),
        tcp_info.server_port,
    );
    match listener.connect(server).await {
        Ok(_) => {
            info!(
                "Listening on TCP: {}:{}",
                tcp_info.server_address, tcp_info.server_port
            );
            // TODO dynamic led count and decouple from tcp client
            let client_message = ClientMessage::Connected { led_count: 100 };
            let encoded: Vec<u8, PAYLOAD_SIZE> = to_vec(&client_message).unwrap();
            listener.write_all(&encoded).await.unwrap();

            loop {
                match listener.read(fixed_buffer.write_buffer()).await {
                    Ok(0) => {
                        info!("Disconnected TCP");
                        break;
                    }
                    Ok(n) => {
                        debug!("read {} bytes from tcp", n);
                        fixed_buffer.write_offset(n);
                    }
                    Err(_) => {
                        error!("error reading from socket");
                    }
                };
                let (server_message, left_over_slice): (ServerMessage, &[u8]) =
                    match take_from_bytes(fixed_buffer.read_buffer()) {
                        Ok(v) => v,
                        Err(_e) => {
                            error!("Partial read");
                            continue;
                        }
                    };
                let bytes_read = fixed_buffer.len() - left_over_slice.len();
                debug!("consume {} buffer bytes", bytes_read);
                fixed_buffer.read_offset(bytes_read);

                match server_message {
                    ServerMessage::Execute { id, command } => {
                        debug!("Executing command id: {}", id);
                        channel_sender.send(command).await;
                    }
                }
            }
        }
        Err(e) => {
            warn!("accept error: {:?}", e);
        }
    }
}
