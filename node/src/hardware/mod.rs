pub mod tasks;
use defmt::Format;
use embassy_rp::Peri;
use embassy_rp::peripherals::{DMA_CH0, PIN_16, PIO0};
use embassy_rp::pio_programs::ws2812::PioWs2812;
use smart_leds::RGB8;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Format)]
pub enum PicoError {
    LedBadInput,
    LedWriteError,
    LedResetError,
}

pub struct LedHardware<'a> {
    pub led_data_pin: Peri<'a, PIN_16>,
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
        if pos >= N {
            return Err(PicoError::LedBadInput);
        }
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
