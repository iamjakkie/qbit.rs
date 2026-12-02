use num::Complex;
use numbrs::Matrix;

use std::cmp::PartialEq;
/// Represents a qubit state as a 2x1 matrix (column vector).
#[derive(Debug, Clone)]
pub struct Qubit {
    pub state: Matrix<Complex<f64>, 2, 1>,
}

impl Qubit {
    /// Create a new qubit with custom coefficients |ψ⟩ = α|0⟩ + β|1⟩
    pub fn new(alpha: Complex<f64>, beta: Complex<f64>) -> Result<Self, &'static str> {
        // Ensure normalization: |α|^2 + |β|^2 = 1
        let norm_sqr = alpha.norm_sqr() + beta.norm_sqr();
        if (norm_sqr - 1.0).abs() > 1e-9 {
            return Err("Coefficients must be normalized: |α|^2 + |β|^2 = 1");
        }

        let state = Matrix::new([[alpha], [beta]]);
        Ok(Self { state })
    }

    /// Returns the default |0⟩ state
    pub fn zero() -> Self {
        Self {
            state: Matrix::new([
                [Complex::new(1.0, 0.0)], // α = 1
                [Complex::new(0.0, 0.0)], // β = 0
            ]),
        }
    }

    /// Returns the default |1⟩ state
    pub fn one() -> Self {
        Self {
            state: Matrix::new([
                [Complex::new(0.0, 0.0)], // α = 0
                [Complex::new(1.0, 0.0)], // β = 1
            ]),
        }
    }

    /// Access the state vector
    pub fn state(&self) -> &Matrix<Complex<f64>, 2, 1> {
        &self.state
    }

    /// Probability of measuring |0⟩
    pub fn prob_zero(&self) -> f64 {
        self.state.elements[0][0].norm_sqr()
    }

    /// Probability of measuring |1⟩
    pub fn prob_one(&self) -> f64 {
        self.state.elements[1][0].norm_sqr()
    }
}

impl PartialEq for Qubit {
    fn eq(&self, other: &Self) -> bool {
        self.state.elements == other.state.elements
    }
}
