//! Single-qubit state and gates.

mod qubit;
mod gate;

pub use qubit::Qubit;
pub use gate::Gate;

#[macro_export]
macro_rules! qubit {
    // Match specific |0⟩ or |1⟩ states
    ("0") => {{
        Qubit::zero()
    }};
    ("1") => {{
        Qubit::one()
    }};
    // Match two arguments for alpha and beta
    ($alpha:expr, $beta:expr) => {{
        let alpha = $alpha;
        let beta = $beta;

        // Check normalization: |alpha|^2 + |beta|^2 = 1
        if (alpha.norm_sqr() + beta.norm_sqr() - 1.0).abs() > 1e-9 {
            Err("Coefficients must be normalized: |alpha|^2 + |beta|^2 = 1")
        } else {
            Ok(Qubit {
                state: Vector::from(vec![alpha, beta]),
            })
        }
    }};
    // Default |0⟩ state if no arguments are provided
    () => {{
        Qubit::zero()
    }};
}
