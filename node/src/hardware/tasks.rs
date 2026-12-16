use crate::Irqs;
use crate::SHARED_CHANNEL;
use crate::hardware::{LedHardware, LedStrand, Ws2812Wrapper};
use defmt::*;
use embassy_rp::pio::Pio;
use embassy_rp::pio_programs::ws2812::{PioWs2812, PioWs2812Program};
use protocol::Command;
use smart_leds::RGB8;

#[embassy_executor::task]
pub async fn led_task(led_hardware: LedHardware<'static>) {
    let receiver = SHARED_CHANNEL.receiver();

    let Pio {
        mut common, sm0, ..
    } = Pio::new(led_hardware.pio, Irqs);

    const NUM_LEDS: usize = 100;
    let data = [RGB8::default(); NUM_LEDS];

    let program = PioWs2812Program::new(&mut common);
    let ws2812: PioWs2812<'_, _, _, NUM_LEDS, _> = PioWs2812::new(
        &mut common,
        sm0,
        led_hardware.dma,
        Irqs,
        led_hardware.led_data_pin,
        &program,
    );

    let mut w = Ws2812Wrapper {
        pio_strand: ws2812,
        data: data,
    };

    loop {
        let command = receiver.receive().await;
        debug!("Command received");
        match command {
            Command::TurnOn => {
                info!("Turning on lights");
            }
            Command::TurnOff => {
                info!("Turning off lights");
                w.reset().unwrap();
                w.update().await.unwrap();
            }
            Command::SetLed { position, r, g, b } => {
                debug!("Setting {} to {},{},{}", position, r, g, b);
                w.set(position as usize, RGB8 { r, g, b }).unwrap();
            }
            Command::Update => {
                debug!("Update");
                w.update().await.unwrap();
            }
        }
    }
}
