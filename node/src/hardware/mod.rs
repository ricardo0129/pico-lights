use crate::Irqs;
use crate::SHARED_CHANNEL;
use defmt::Format;
use defmt::*;
use device_protocol::Command;
use embassy_rp::Peri;
use embassy_rp::peripherals::{DMA_CH0, PIN_16, PIO0};
use embassy_rp::pio::Pio;
use embassy_rp::pio_programs::ws2812::{PioWs2812, PioWs2812Program};
use smart_leds::RGB8;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Format)]
pub enum PicoError {
    LedWriteError,
    LedResetError,
}

pub struct LedHardware<'a> {
    pub pin_1: Peri<'a, PIN_16>,
    pub pio: Peri<'a, PIO0>,
    pub dma: Peri<'a, DMA_CH0>,
}

pub struct Ws2812Wrapper<
    'd,
    P: embassy_rp::pio::Instance,
    const S: usize,
    const N: usize,
    Order: embassy_rp::pio_programs::ws2812::RgbColorOrder,
> {
    pub pio_strand: PioWs2812<'d, P, S, N, Order>,
    pub data: [RGB8; N],
}

pub trait LedStrand {
    fn set(&mut self, pos: usize, color: RGB8) -> Result<(), PicoError>;
    async fn update(&mut self) -> Result<(), PicoError>;
    fn reset(&mut self) -> Result<(), PicoError>;
}

impl<
    'd,
    P: embassy_rp::pio::Instance,
    const S: usize,
    const N: usize,
    Order: embassy_rp::pio_programs::ws2812::RgbColorOrder,
> LedStrand for Ws2812Wrapper<'d, P, S, N, Order>
{
    fn set(&mut self, pos: usize, color: RGB8) -> Result<(), PicoError> {
        self.data[pos] = color;
        Ok(())
    }
    fn reset(&mut self) -> Result<(), PicoError> {
        self.data.fill(RGB8::default());
        Ok(())
    }
    async fn update(&mut self) -> Result<(), PicoError> {
        self.pio_strand.write(&self.data).await;
        Ok(())
    }
}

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
        led_hardware.pin_1,
        &program,
    );

    let mut w = Ws2812Wrapper {
        pio_strand: ws2812,
        data: data,
    };

    loop {
        let command = receiver.receive().await;
        match command {
            Command::TurnOn => {
                info!("Turning on lights");
            }
            Command::TurnOff => {
                info!("Turning off lights");
                w.reset().unwrap();
                w.update().await.unwrap();
            }
            Command::SetLed { id, r, g, b } => {
                debug!("Setting {} to {},{},{}", id, r, g, b);
                w.set(id as usize, RGB8 { r, g, b }).unwrap();
            }
            Command::Update => {
                debug!("Update");
                w.update().await.unwrap();
            }
        }
    }
}
