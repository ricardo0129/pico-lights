use crate::SHARED_CHANNEL;
use crate::network::TcpInfo;
use core::str::FromStr;
use defmt::*;
use defmt_rtt as _;
use device_application::{CommandSink, client_protocol};
use device_buffer::ByteBuffer;
use device_protocol::Command;
use embassy_net::Stack;
use embassy_net::tcp::TcpSocket;
use embassy_net::{IpAddress, IpEndpoint};
use embassy_sync::blocking_mutex::raw::RawMutex;
use embassy_sync::channel::Sender;
use panic_probe as _;

const TCP_BUFFER_SIZE: usize = 4096;
//TODO make payload size dynamic
const PAYLOAD_SIZE: usize = 32;

pub struct EmbassyCommandSink<'a, M: RawMutex, const N: usize>(pub Sender<'a, M, Command, N>);

impl<M: RawMutex, const N: usize> CommandSink for EmbassyCommandSink<'_, M, N> {
    fn send(&mut self, command: Command) -> impl Future<Output = ()> {
        self.0.send(command)
    }
}

#[embassy_executor::task]
pub async fn tcp_client_task(stack: Stack<'static>, tcp_info: TcpInfo<'static>) {
    let channel_sender = EmbassyCommandSink(SHARED_CHANNEL.sender());
    let mut rx_buffer = [0; TCP_BUFFER_SIZE];
    let mut tx_buffer = [0; TCP_BUFFER_SIZE];

    let fixed_buffer: ByteBuffer<PAYLOAD_SIZE> = ByteBuffer::new();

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
            client_protocol(fixed_buffer, listener, channel_sender).await;
        }
        Err(e) => {
            warn!("accept error: {:?}", e);
        }
    }
}
