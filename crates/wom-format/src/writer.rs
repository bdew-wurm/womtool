use crate::error::WomError;
use crate::matrix::Matrix4;
use crate::reader::MAX_STRING_LEN;

/// Little-endian byte buffer builder.
pub(crate) struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn write_bool(&mut self, value: bool) {
        self.buf.push(u8::from(value));
    }

    pub fn write_i16(&mut self, value: i16) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_i32(&mut self, value: i32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_count(&mut self, count: usize) -> Result<(), WomError> {
        let count = i32::try_from(count).map_err(|_| WomError::TooManyElements(count))?;
        self.write_i32(count);
        Ok(())
    }

    pub fn write_f32(&mut self, value: f32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_f32_array<const N: usize>(&mut self, values: &[f32; N]) {
        for value in values {
            self.write_f32(*value);
        }
    }

    pub fn write_matrix(&mut self, matrix: &Matrix4) {
        self.write_f32_array(&matrix.0);
    }

    pub fn write_string(&mut self, value: &str) -> Result<(), WomError> {
        if value.len() > MAX_STRING_LEN {
            return Err(WomError::StringTooLong(value.len()));
        }
        self.write_i32(value.len() as i32);
        self.buf.extend_from_slice(value.as_bytes());
        Ok(())
    }
}
