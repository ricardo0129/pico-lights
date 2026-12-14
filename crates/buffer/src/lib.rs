#![no_std]

pub struct FixedBuffer<const N: usize, T: Default + Copy> {
    buffer: [T; N],
    pointer: usize,
}

impl<const N: usize, T: Default + Copy> FixedBuffer<N, T> {
    pub fn new() -> Self {
        Self {
            buffer: [T::default(); N],
            pointer: 0,
        }
    }

    pub fn write_buffer(&mut self) -> &mut [T] {
        &mut self.buffer[self.pointer..]
    }

    pub fn write_offset(&mut self, s: usize) {
        self.pointer += s;
    }

    pub fn read_buffer(&self) -> &[T] {
        &self.buffer
    }

    pub fn read_offset(&mut self, s: usize) {
        //TODO make reads more efficient
        self.buffer.rotate_left(s);
        self.pointer -= s;
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_buffer() {
        let mut f: FixedBuffer<5, u32> = FixedBuffer::new();
        for i in 0..5 {
            f.write_buffer()[i] = i as u32;
        }
        assert_eq!(f.read_buffer(), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_read_offset() {
        let mut f: FixedBuffer<5, u32> = FixedBuffer::new();
        for i in 0..5 {
            f.write_buffer()[i] = i as u32;
        }
        f.write_offset(5);
        f.read_offset(2);
        assert_eq!(f.read_buffer(), [2, 3, 4, 0, 1]);
    }
}
