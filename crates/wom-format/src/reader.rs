use crate::error::WomError;
use crate::matrix::Matrix4;

/// Maximum string length in bytes accepted by the reference Java loader.
pub(crate) const MAX_STRING_LEN: usize = 65535;

/// Little-endian cursor over an in-memory byte slice.
pub(crate) struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], WomError> {
        let available = self.remaining();
        if n > available {
            return Err(WomError::UnexpectedEof {
                offset: self.pos,
                needed: n,
                available,
            });
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    pub fn read_u8(&mut self) -> Result<u8, WomError> {
        Ok(self.take(1)?[0])
    }

    pub fn read_bool(&mut self) -> Result<bool, WomError> {
        Ok(self.read_u8()? != 0)
    }

    pub fn read_i16(&mut self) -> Result<i16, WomError> {
        let b = self.take(2)?;
        Ok(i16::from_le_bytes([b[0], b[1]]))
    }

    pub fn read_i32(&mut self) -> Result<i32, WomError> {
        let b = self.take(4)?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_f32(&mut self) -> Result<f32, WomError> {
        let b = self.take(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_f32_array<const N: usize>(&mut self) -> Result<[f32; N], WomError> {
        let mut out = [0.0f32; N];
        for value in &mut out {
            *value = self.read_f32()?;
        }
        Ok(out)
    }

    pub fn read_matrix(&mut self) -> Result<Matrix4, WomError> {
        Ok(Matrix4(self.read_f32_array::<16>()?))
    }

    pub fn read_string(&mut self) -> Result<String, WomError> {
        let len_offset = self.pos;
        let len = self.read_i32()?;
        if len < 0 {
            return Err(WomError::NegativeLength {
                value: len,
                offset: len_offset,
            });
        }
        let len = len as usize;
        if len > MAX_STRING_LEN {
            return Err(WomError::StringTooLong(len));
        }
        let start = self.pos;
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|_| WomError::InvalidUtf8 { offset: start })
    }

    /// Reads a non-negative element count and verifies that at least
    /// `min_element_size` bytes remain per element. This guards against
    /// absurd allocations when parsing corrupt input.
    pub fn read_count(&mut self, min_element_size: usize) -> Result<usize, WomError> {
        let offset = self.pos;
        let count = self.read_i32()?;
        if count < 0 {
            return Err(WomError::NegativeLength {
                value: count,
                offset,
            });
        }
        let count = count as usize;
        let available = self.remaining();
        let needed = count.saturating_mul(min_element_size);
        if needed > available {
            return Err(WomError::UnexpectedEof {
                offset: self.pos,
                needed,
                available,
            });
        }
        Ok(count)
    }

    /// Ensures the entire input was consumed.
    pub fn finish(&self) -> Result<(), WomError> {
        if self.remaining() != 0 {
            return Err(WomError::TrailingData(self.remaining()));
        }
        Ok(())
    }
}
