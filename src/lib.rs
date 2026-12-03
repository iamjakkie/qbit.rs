//! Single-qubit state and gates.

mod gate;
mod qubit;

pub use gate::Gate;
pub use qubit::Qubit;

#[macro_export]
macro_rules! qubit {
    // |0⟩ and |1⟩
    (0) => {
        $crate::Qubit::zero()
    };
    (1) => {
        $crate::Qubit::one()
    };
    // Match two arguments for alpha and beta
    ($alpha:expr, $beta:expr) => {
        $crate::Qubit::new($alpha, $beta)
    };
    // Default |0⟩ state if no arguments are provided
    () => {
        $crate::Qubit::zero()
    };
}
