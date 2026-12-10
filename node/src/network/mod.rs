use crate::{Irqs, SHARED_CHANNEL};
use core::str::FromStr;
use cyw43::{JoinOptions, aligned_bytes};
use cyw43_pio::{DEFAULT_CLOCK_DIVIDER, PioSpi};
use defmt::*;
use defmt_rtt as _;
use device_protocol::{ClientMessage, ServerMessage};
use embassy_executor::Spawner;
use embassy_net::Stack;
use embassy_net::tcp::TcpSocket;
use embassy_net::{Config, StackResources};
use embassy_net::{IpAddress, IpEndpoint};
use embassy_rp::Peri;
use embassy_rp::clocks::RoscRng;
use embassy_rp::dma;
use embassy_rp::gpio::{Level, Output};
use embassy_rp::peripherals::{DMA_CH1, PIN_23, PIN_24, PIN_25, PIN_29, PIO1};
use embassy_rp::pio::Pio;
use embedded_io_async::Write;
use panic_probe as _;
use postcard::from_bytes;
use postcard::heapless_v0_9::{heapless::Vec, to_vec};
use static_cell::StaticCell;

pub struct NetworkInfo<'a> {
    pub wifi_network: &'a str,
    pub wifi_password: &'a str,
}

pub struct NetworkHardware<'a> {
    pub pwr_pin: Peri<'a, PIN_23>,
    pub cs_pin: Peri<'a, PIN_25>,
    pub pio: Peri<'a, PIO1>,
    pub p1: Peri<'a, PIN_24>,
    pub p2: Peri<'a, PIN_29>,
    pub dma: Peri<'a, DMA_CH1>,
}

#[embassy_executor::task]
async fn cyw43_task(
    runner: cyw43::Runner<'static, cyw43::SpiBus<Output<'static>, PioSpi<'static, PIO1, 0>>>,
) -> ! {
    runner.run().await
}

#[embassy_executor::task]
async fn net_task(mut runner: embassy_net::Runner<'static, cyw43::NetDriver<'static>>) -> ! {
    runner.run().await
}

pub async fn initialize_tcp(
    spawner: &Spawner,
    network_info: NetworkInfo<'static>,
    network_hardware: NetworkHardware<'static>,
) -> Stack<'static> {
    info!("network: {} password: ...", network_info.wifi_network,);
    let mut rng = RoscRng;

    let fw = aligned_bytes!("../../firmware/43439A0.bin");
    let clm = aligned_bytes!("../../firmware/43439A0_clm.bin");
    let nvram = aligned_bytes!("../../firmware/nvram_rp2040.bin");

    let pwr = Output::new(network_hardware.pwr_pin, Level::Low);
    let cs = Output::new(network_hardware.cs_pin, Level::High);
    let mut pio = Pio::new(network_hardware.pio, Irqs);
    let spi = PioSpi::new(
        &mut pio.common,
        pio.sm0,
        DEFAULT_CLOCK_DIVIDER,
        pio.irq0,
        cs,
        network_hardware.p1,
        network_hardware.p2,
        dma::Channel::new(network_hardware.dma, Irqs),
    );

    static STATE: StaticCell<cyw43::State> = StaticCell::new();
    let state = STATE.init(cyw43::State::new());
    let (net_device, mut control, runner) = cyw43::new(state, pwr, spi, fw, nvram).await;
    spawner.spawn(unwrap!(cyw43_task(runner)));

    control.init(clm).await;
    control
        .set_power_management(cyw43::PowerManagementMode::PowerSave)
        .await;
    let config = Config::dhcpv4(Default::default());

    // Generate random seed
    let seed = rng.next_u64();

    // Init network stack
    static RESOURCES: StaticCell<StackResources<3>> = StaticCell::new();
    // cyw43 receives each frame with its bus headers straight into these buffers.
    let (stack, runner) = embassy_net::new(
        net_device,
        config,
        RESOURCES.init(StackResources::new()),
        seed,
    );

    spawner.spawn(unwrap!(net_task(runner)));

    while let Err(err) = control
        .join(
            network_info.wifi_network,
            JoinOptions::new(network_info.wifi_password.as_bytes()),
        )
        .await
    {
        info!("join failed: {:?}", err);
    }

    info!("waiting for link...");
    stack.wait_link_up().await;

    info!("waiting for DHCP...");
    stack.wait_config_up().await;

    // And now we can use it!
    info!("Stack is up!");
    stack
}

//TODO make payload size dynamic
const PAYLOAD_SIZE: usize = 32;

pub struct TcpInfo<'a> {
    pub server_address: &'a str,
    pub server_port: u16,
}

use embedded_io_async::Read;
use postcard::take_from_bytes;

pub fn read_from_stream(buf: &mut [u8]) -> (usize, Option<ServerMessage>) {
    info!("before {}", buf.len());
    let (message, byte_slice): (ServerMessage, &[u8]) = match take_from_bytes(buf) {
        Ok(v) => v,
        Err(e) => {
            info!("{}", buf);
            return (0, None);
        }
    };
    info!("after {}", buf.len());
    (buf.len() - byte_slice.len(), Some(message))
}

#[embassy_executor::task]
pub async fn tcp_client_task(stack: Stack<'static>, tcp_info: TcpInfo<'static>) {
    let channel_sender = SHARED_CHANNEL.sender();
    let mut rx_buffer = [0; 4096];
    let mut tx_buffer = [0; 4096];
    let mut buf = [0; PAYLOAD_SIZE];
    let mut buf_pointer = 0;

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
                info!("Reading");
                match listener.read(&mut buf[buf_pointer..]).await {
                    Ok(0) => {
                        info!("Disconnected TCP");
                        break;
                    }
                    Ok(n) => {
                        buf_pointer += n;
                    }
                    Err(_) => {
                        error!("error reading from socket");
                    }
                };
                let (server_message, left_over_slice): (ServerMessage, &[u8]) =
                    match take_from_bytes(&buf) {
                        Ok(v) => v,
                        Err(e) => {
                            error!("Partial read");
                            continue;
                        }
                    };
                let bytes_read = buf.len() - left_over_slice.len();
                info!("read {} bytes", bytes_read);
                //TODO make reads more efficient. Currently shifts happen on every read
                buf.rotate_left(bytes_read);
                buf_pointer -= bytes_read;

                match server_message {
                    ServerMessage::Execute { id, command } => {
                        info!("Executing command id: {}", id);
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
