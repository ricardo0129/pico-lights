#![no_std]

use defmt::debug;
use embedded_io_async::{Read, Write};
use postcard;
use postcard::heapless_v0_9::{heapless::Vec, to_vec};
use postcard::take_from_bytes;
use serde::Serialize;
use serde::de::DeserializeOwned;

pub struct ByteBuffer<const N: usize> {
    buffer: [u8; N],
    pointer: usize,
}

impl<const N: usize> ByteBuffer<N> {
    pub fn new() -> Self {
        Self {
            buffer: [0; N],
            pointer: 0,
        }
    }

    pub fn writable(&mut self) -> &mut [u8] {
        &mut self.buffer[self.pointer..]
    }

    pub fn advance_mut(&mut self, s: usize) {
        self.pointer += s;
    }

    pub fn readable(&self) -> &[u8] {
        &self.buffer[..self.pointer]
    }

    pub fn advance(&mut self, s: usize) {
        //TODO make reads more efficient
        self.buffer.rotate_left(s);
        self.pointer -= s;
    }

    pub fn len(&self) -> usize {
        self.pointer
    }
}

#[derive(Clone, Debug)]
pub enum ConnectionError {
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

    fn parse_frame<M: DeserializeOwned>(&mut self) -> Result<Option<M>, ConnectionError> {
        let (message, bytes_read) = match take_from_bytes::<M>(self.buffer.readable()) {
            Ok((message, left_over_slice)) => (message, self.buffer.len() - left_over_slice.len()),
            //TODO only return None on partial reads
            Err(_) => return Ok(None),
        };
        debug!("consume {} buffer bytes", bytes_read);
        debug!("{}", self.buffer.readable()[..bytes_read]);
        self.buffer.advance(bytes_read);
        Ok(Some(message))
    }

    pub async fn read_frame<M: DeserializeOwned>(&mut self) -> Result<Option<M>, ConnectionError> {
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
                        return Err(ConnectionError::Incomplete);
                    }
                }
                Ok(n) => {
                    debug!("Received {} bytes", n);
                    self.buffer.advance_mut(n);
                }
                Err(_) => {
                    return Err(ConnectionError::ConnectionClosed);
                }
            }
        }
    }

    pub async fn write_frame<M: Serialize>(&mut self, frame: &M) -> Result<(), ConnectionError> {
        let serialized: Vec<u8, 32> = to_vec(frame).unwrap();
        debug!("Writing frame: {}", serialized);
        self.stream.write_all(&serialized).await.unwrap();
        self.stream.flush().await.unwrap();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_frame() {}

    #[test]
    fn test_write_frame() {}

    #[test]
    fn test_write_buffer() {
        let mut f: ByteBuffer<5> = ByteBuffer::new();
        for i in 0..5 {
            f.write_buffer()[i] = i as u8;
        }
        assert_eq!(f.read_buffer(), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_read_offset() {
        let mut f: ByteBuffer<5> = ByteBuffer::new();
        for i in 0..5 {
            f.write_buffer()[i] = i as u8;
        }
        f.write_offset(5);
        f.read_offset(2);
        assert_eq!(f.read_buffer(), [2, 3, 4, 0, 1]);
    }
}
