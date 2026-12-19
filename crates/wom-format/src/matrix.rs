/// A 4x4 matrix stored in row-major order, matching the `m00..m33` field
/// layout of the Java `Matrix4f` used by the reference WOM loader.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix4(pub [f32; 16]);

impl Matrix4 {
    /// Returns the identity matrix.
    pub const fn identity() -> Self {
        Self([
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Returns the element at `row`, `column` (both 0-based).
    pub fn get(&self, row: usize, column: usize) -> f32 {
        self.0[row * 4 + column]
    }

    /// Sets the element at `row`, `column` (both 0-based).
    pub fn set(&mut self, row: usize, column: usize, value: f32) {
        self.0[row * 4 + column] = value;
    }

    /// Returns the raw row-major elements.
    pub fn as_array(&self) -> &[f32; 16] {
        &self.0
    }
}

impl Default for Matrix4 {
    fn default() -> Self {
        Self::identity()
    }
}
