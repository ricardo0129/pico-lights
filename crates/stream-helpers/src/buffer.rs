#[derive(Debug)]
pub enum Error {
    CapacityExcedded,
    InvalidRead,
}

pub struct ByteBuffer<const N: usize> {
    buffer: [u8; N],
    read_pointer: usize,
    write_pointer: usize,
}

impl<const N: usize> ByteBuffer<N> {
    pub fn new() -> Self {
        Self {
            buffer: [0; N],
            read_pointer: 0,
            write_pointer: 0,
        }
    }

    pub fn writable(&mut self) -> &mut [u8] {
        &mut self.buffer[self.write_pointer..]
    }

    pub fn advance_mut(&mut self, s: usize) -> Result<(), Error> {
        if self.write_pointer + s > N {
            return Err(Error::CapacityExcedded);
        }
        self.write_pointer += s;
        if self.write_pointer == N {
            self.compact();
        }
        Ok(())
    }

    pub fn readable(&self) -> &[u8] {
        &self.buffer[self.read_pointer..self.write_pointer]
    }

    fn compact(&mut self) {
        let buffer_len = self.len();
        self.buffer
            .copy_within(self.read_pointer..self.write_pointer, 0);
        self.read_pointer = 0;
        self.write_pointer = buffer_len;
    }

    pub fn advance(&mut self, s: usize) -> Result<(), Error> {
        if self.read_pointer + s > N {
            return Err(Error::InvalidRead);
        }
        self.read_pointer += s;
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.write_pointer - self.read_pointer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_buffer() {
        let mut f: ByteBuffer<5> = ByteBuffer::new();
        for i in 0..5 {
            f.writable()[i] = i as u8;
        }
        f.advance_mut(5).unwrap();
        assert_eq!(f.readable(), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_write_read_buffer() {
        let mut f: ByteBuffer<5> = ByteBuffer::new();
        for i in 0..5 {
            f.writable()[i] = i as u8;
        }
        f.advance_mut(5).unwrap();
        f.advance(2).unwrap();
        assert_eq!(f.readable(), [2, 3, 4]);
    }

    #[test]
    fn test_compact_buffer() {
        let mut f: ByteBuffer<5> = ByteBuffer::new();
        for i in 0..5 {
            f.writable()[i] = i as u8;
        }
        f.advance_mut(5).unwrap();
        f.advance(2).unwrap();
        f.compact();
        assert_eq!(f.readable(), [2, 3, 4]);
    }
}
