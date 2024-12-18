use numbrs::Matrix;
use num::Complex;
use crate::qubit::Qubit;

#[derive(Debug, Clone)]
pub struct Gate {
    matrix: Matrix<Complex<f64>, 2, 2>,
}

impl Gate {
    /// Creates a new quantum gate from a 2x2 matrix.
    pub fn new(matrix: Matrix<Complex<f64>, 2, 2>) -> Self {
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
            [Complex::new(factor, 0.0), Complex::new(factor, 0.0)],  // [1/√2, 1/√2]
            [Complex::new(factor, 0.0), Complex::new(-factor, 0.0)], // [1/√2, -1/√2]
        ]))
    }

    /// Applies the gate to a qubit and returns the resulting qubit state.
    pub fn apply(&self, qubit: &Qubit) -> Qubit {
        let new_state = self.matrix * qubit.state().clone(); // Matrix-vector multiplication
        Qubit {
            state: new_state,
        }
    }
}