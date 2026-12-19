/// A 4x4 matrix stored in row-major order, matching the `m00..m33` field
/// layout of the Java `Matrix4f` used by the reference WOM loader.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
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

    /// Returns a translation matrix with the given offset in the last column.
    pub const fn translation(x: f32, y: f32, z: f32) -> Self {
        Self([
            1.0, 0.0, 0.0, x, //
            0.0, 1.0, 0.0, y, //
            0.0, 0.0, 1.0, z, //
            0.0, 0.0, 0.0, 1.0,
        ])
    }

    /// Multiplies two row-major 4x4 matrices (`self * rhs`).
    pub fn mul(&self, rhs: &Matrix4) -> Matrix4 {
        let mut out = [0.0f32; 16];
        for row in 0..4 {
            for col in 0..4 {
                let mut sum = 0.0f32;
                for k in 0..4 {
                    sum += self.get(row, k) * rhs.get(k, col);
                }
                out[row * 4 + col] = sum;
            }
        }
        Matrix4(out)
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

#[cfg(test)]
mod tests {
    use super::Matrix4;

    #[test]
    fn translation_places_offset_in_last_column() {
        let m = Matrix4::translation(1.0, 2.0, 3.0);
        assert_eq!(m.get(0, 3), 1.0);
        assert_eq!(m.get(1, 3), 2.0);
        assert_eq!(m.get(2, 3), 3.0);
        assert_eq!(m.get(3, 3), 1.0);
        assert_eq!(m.get(0, 0), 1.0);
        assert_eq!(m.get(1, 1), 1.0);
        assert_eq!(m.get(2, 2), 1.0);
    }

    #[test]
    fn multiply_translations_adds_offsets() {
        let a = Matrix4::translation(1.0, 2.0, 3.0);
        let b = Matrix4::translation(10.0, 20.0, 30.0);
        let product = a.mul(&b);
        assert_eq!(product.get(0, 3), 11.0);
        assert_eq!(product.get(1, 3), 22.0);
        assert_eq!(product.get(2, 3), 33.0);
        assert_eq!(product.get(3, 3), 1.0);
    }

    #[test]
    fn multiply_with_identity_is_identity() {
        let m = Matrix4::translation(4.0, 5.0, 6.0);
        assert_eq!(m.mul(&Matrix4::identity()), m);
        assert_eq!(Matrix4::identity().mul(&m), m);
    }
}
