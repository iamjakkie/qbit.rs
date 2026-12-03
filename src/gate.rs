use crate::qubit::Qubit;
use num::Complex;
use numbrs::Matrix;

#[derive(Debug, Clone)]
pub struct Gate {
    matrix: Matrix<Complex<f64>, 2, 2>,
}

impl Gate {
    /// Builds a gate from a 2×2 matrix. Private so the public API is the known unitaries.
    fn new(matrix: Matrix<Complex<f64>, 2, 2>) -> Self {
        Self { matrix }
    }

    pub fn not() -> Self {
        Self::new(Matrix::new([
            [Complex::new(0.0, 0.0), Complex::new(1.0, 0.0)], // [0, 1]
            [Complex::new(1.0, 0.0), Complex::new(0.0, 0.0)], // [1, 0]
        ]))
    }

    /// Returns the Pauli-X gate
    pub fn x() -> Self {
        Self::new(Matrix::new([
            [Complex::new(0.0, 0.0), Complex::new(1.0, 0.0)], // [0, 1]
            [Complex::new(1.0, 0.0), Complex::new(0.0, 0.0)], // [1, 0]
        ]))
    }

    /// Returns the Pauli-Z gate
    pub fn z() -> Self {
        Self::new(Matrix::new([
            [Complex::new(1.0, 0.0), Complex::new(0.0, 0.0)], // [1, 0]
            [Complex::new(0.0, 0.0), Complex::new(-1.0, 0.0)], // [0, -1]
        ]))
    }

    /// Returns the Hadamard gate
    pub fn h() -> Self {
        let factor = 1.0 / 2.0f64.sqrt();
        Self::new(Matrix::new([
            [Complex::new(factor, 0.0), Complex::new(factor, 0.0)], // [1/√2, 1/√2]
            [Complex::new(factor, 0.0), Complex::new(-factor, 0.0)], // [1/√2, -1/√2]
        ]))
    }

    /// Applies the gate to a qubit and returns the resulting qubit state.
    pub fn apply(&self, qubit: &Qubit) -> Qubit {
        let new_state = self.matrix * *qubit.state(); // Matrix-vector multiplication
        Qubit { state: new_state }
    }
}
