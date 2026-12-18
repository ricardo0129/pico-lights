use crate::buffer::ByteBuffer;
use defmt::debug;
use embedded_io_async::{Read, Write};
use postcard;
use postcard::heapless_v0_9::{heapless::Vec, to_vec};
use postcard::take_from_bytes;
use serde::Serialize;
use serde::de::DeserializeOwned;

#[derive(Clone, Debug)]
pub enum Error {
    ConnectionClosed,
    Incomplete,
}

pub struct Connection<const N: usize, T: Read + Write> {
    stream: T,
    buffer: ByteBuffer<N>,
}

impl<const N: usize, T: Read + Write> Connection<N, T> {
    pub fn new(stream: T) -> Self {
        Self {
            stream,
            buffer: ByteBuffer::new(),
        }
    }

    fn parse_frame<M: DeserializeOwned>(&mut self) -> Result<Option<M>, Error> {
        let (message, bytes_read) = match take_from_bytes::<M>(self.buffer.readable()) {
            Ok((message, left_over_slice)) => (message, self.buffer.len() - left_over_slice.len()),
            //TODO only return None on partial reads
            Err(_) => return Ok(None),
        };
        debug!("consume {} buffer bytes", bytes_read);
        debug!("{}", self.buffer.readable()[..bytes_read]);
        self.buffer.advance(bytes_read).unwrap();
        Ok(Some(message))
    }

    pub async fn read_frame<M: DeserializeOwned>(&mut self) -> Result<Option<M>, Error> {
        loop {
            if let Some(frame) = self.parse_frame()? {
                debug!("Frame parsable");
                return Ok(Some(frame));
            }

            match self.stream.read(self.buffer.writable()).await {
                Ok(0) => {
                    if self.buffer.len() == 0 {
                        return Ok(None);
                    } else {
                        return Err(Error::Incomplete);
                    }
                }
                Ok(n) => {
                    debug!("Received {} bytes", n);
                    self.buffer.advance_mut(n).unwrap();
                }
                Err(_) => {
                    return Err(Error::ConnectionClosed);
                }
            }
        }
    }

    pub async fn write_frame<M: Serialize>(&mut self, frame: &M) -> Result<(), Error> {
        let serialized: Vec<u8, 32> = to_vec(frame).unwrap();
        self.stream.write_all(&serialized).await.unwrap();
        self.stream.flush().await.unwrap();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::convert::Infallible;
    use embedded_io_async::{ErrorType, Read, Write};
    use serde::{Deserialize, Serialize};
    struct MockStream {
        buffer: [u8; 32],
        len: usize,
    }
    impl ErrorType for MockStream {
        type Error = Infallible;
    }

    impl Read for MockStream {
        async fn read(&mut self, b: &mut [u8]) -> Result<usize, <Self as ErrorType>::Error> {
            b[..self.len].copy_from_slice(&self.buffer[0..self.len]);
            Ok(b.len())
        }
    }
    impl Write for MockStream {
        async fn write(&mut self, b: &[u8]) -> Result<usize, <Self as ErrorType>::Error> {
            self.buffer[..b.len()].copy_from_slice(b);
            self.len += b.len();
            Ok(b.len())
        }
        async fn flush(&mut self) -> Result<(), <Self as ErrorType>::Error> {
            Ok(())
        }
    }

    #[derive(Serialize, Deserialize, PartialEq)]
    struct MockMessage {
        value: u32,
        flag: bool,
    }

    #[tokio::test]
    async fn write_read_frame() {
        let stream = MockStream {
            buffer: [0; 32],
            len: 0,
        };
        let mut connection: Connection<32, _> = Connection::new(stream);
        let original_message = MockMessage {
            value: 12,
            flag: true,
        };
        connection.write_frame(&original_message).await.unwrap();
        let message: Option<MockMessage> = connection.read_frame().await.unwrap();
        assert!(message.is_some_and(|m| m == original_message));
    }
}
