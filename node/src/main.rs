#![no_std]
#![no_main]
#![allow(async_fn_in_trait)]

pub mod hardware;
pub mod network;
use crate::hardware::{LedHardware, tasks::led_task};
use crate::network::{NetworkHardware, NetworkInfo, TcpInfo};
use defmt::*;
use defmt_rtt as _;
use device_protocol::Command;
use embassy_executor::Spawner;
use embassy_rp::peripherals::{DMA_CH0, DMA_CH1, PIO0, PIO1};
use embassy_rp::pio::InterruptHandler;
use embassy_rp::{bind_interrupts, dma};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use panic_probe as _;

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => InterruptHandler<PIO0>;
    PIO1_IRQ_0 => InterruptHandler<PIO1>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>, dma::InterruptHandler<DMA_CH1>;
});

static SHARED_CHANNEL: Channel<CriticalSectionRawMutex, Command, 3> = Channel::new();

use crate::network::{initialize_tcp, tasks::tcp_client_task};

#[embassy_executor::main(
    executor = "embassy_rp::executor::Executor",
    entry = "cortex_m_rt::entry"
)]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    info!("Initializing");

    let network_info = NetworkInfo {
        wifi_network: env!("WIFI_NETWORK"),
        wifi_password: env!("WIFI_PASSWORD"),
    };

    let tcp_info = TcpInfo {
        server_address: env!("SERVER_ADDRESS"),
        server_port: 4242,
    };

    let network_pins = NetworkHardware {
        pwr_pin: p.PIN_23,
        cs_pin: p.PIN_25,
        pio: p.PIO1,
        p1: p.PIN_24,
        p2: p.PIN_29,
        dma: p.DMA_CH1,
    };
    let net_stack = initialize_tcp(&spawner, network_info, network_pins).await;
    spawner.spawn(tcp_client_task(net_stack, tcp_info).unwrap());

    let led_hardware = LedHardware {
        led_data_pin: p.PIN_16,
        pio: p.PIO0,
        dma: p.DMA_CH0,
    };
    spawner.spawn(led_task(led_hardware).unwrap());
}
