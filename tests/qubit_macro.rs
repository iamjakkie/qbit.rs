use num::Complex;

#[test]
fn qubit_macro_forms_work_without_importing_types() {
    let default_state = qbitrs::qubit!();
    let zero = qbitrs::qubit!("0");
    let one = qbitrs::qubit!("1");
    assert_eq!(default_state, zero);
    assert_ne!(zero, one);

    let normalized = qbitrs::qubit!(Complex::new(1.0, 0.0), Complex::new(0.0, 0.0))
        .expect("normalized amplitudes");
    assert_eq!(normalized, zero);

    let nan = qbitrs::qubit!(Complex::new(f64::NAN, 0.0), Complex::new(0.0, 0.0));
    assert!(nan.is_err());
}

#[test]
fn new_rejects_non_finite_amplitudes() {
    let zero = Complex::new(0.0, 0.0);
    let nan = Complex::new(f64::NAN, 0.0);
    let infinite = Complex::new(f64::INFINITY, 0.0);

    assert!(qbitrs::Qubit::new(nan, zero).is_err());
    assert!(qbitrs::Qubit::new(zero, Complex::new(0.0, f64::NAN)).is_err());
    assert!(qbitrs::Qubit::new(infinite, zero).is_err());
    assert!(qbitrs::Qubit::new(Complex::new(0.5, 0.0), Complex::new(0.5, 0.0)).is_err());
    assert!(qbitrs::Qubit::new(Complex::new(1.0, 0.0), zero).is_ok());
}
