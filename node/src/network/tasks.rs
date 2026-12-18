use crate::SHARED_CHANNEL;
use crate::network::TcpInfo;
use application::{CommandSink, client_protocol};
use core::str::FromStr;
use defmt::*;
use defmt_rtt as _;
use embassy_net::Stack;
use embassy_net::tcp::TcpSocket;
use embassy_net::{IpAddress, IpEndpoint};
use embassy_sync::blocking_mutex::raw::RawMutex;
use embassy_sync::channel::Sender;
use panic_probe as _;
use protocol::Command;
use stream_helpers::connection::Connection;

const TCP_BUFFER_SIZE: usize = 4096;

pub struct EmbassyCommandSink<'a, M: RawMutex, const N: usize>(pub Sender<'a, M, Command, N>);

impl<M: RawMutex, const N: usize> CommandSink for EmbassyCommandSink<'_, M, N> {
    fn send(&self, command: Command) -> impl Future<Output = ()> {
        self.0.send(command)
    }
}

#[embassy_executor::task]
pub async fn tcp_client_task(stack: Stack<'static>, tcp_info: TcpInfo<'static>) {
    info!("Starting tcp client task");
    let channel_sender = EmbassyCommandSink(SHARED_CHANNEL.sender());
    let mut rx_buffer = [0; TCP_BUFFER_SIZE];
    let mut tx_buffer = [0; TCP_BUFFER_SIZE];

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
            let connection: Connection<4096, _> = Connection::new(listener);
            client_protocol(connection, channel_sender).await;
        }
        Err(e) => {
            warn!("accept error: {:?}", e);
        }
    }
}
