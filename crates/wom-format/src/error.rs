use std::io;

/// Errors that can occur while reading or writing WOM data.
#[derive(Debug, thiserror::Error)]
pub enum WomError {
    #[error("unexpected end of input at offset {offset}: needed {needed} bytes, {available} available")]
    UnexpectedEof {
        offset: usize,
        needed: usize,
        available: usize,
    },

    #[error("invalid UTF-8 in string at offset {offset}")]
    InvalidUtf8 { offset: usize },

    #[error("string length {0} exceeds maximum of 65535 bytes")]
    StringTooLong(usize),

    #[error("negative length or count {value} at offset {offset}")]
    NegativeLength { value: i32, offset: usize },

    #[error("invalid index {value} at offset {offset}")]
    InvalidIndex { value: i16, offset: usize },

    #[error("too many elements: {0} exceeds the format limit of 2147483647")]
    TooManyElements(usize),

    #[error("mesh '{mesh}' vertex {vertex}: attribute '{attribute}' is {present} but mesh flag requires it to be {expected}")]
    VertexAttributeMismatch {
        mesh: String,
        vertex: usize,
        attribute: &'static str,
        present: bool,
        expected: bool,
    },

    #[error("trailing data: {0} bytes remaining after parsing")]
    TrailingData(usize),

    #[error("io error: {0}")]
    Io(#[from] io::Error),
}
