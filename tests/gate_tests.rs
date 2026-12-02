#[cfg(test)]
mod tests {
    use qbitrs::{qubit, Gate, Qubit};

    #[test]
    fn test_gate_apply() {
        let q0 = qubit!("0");
        let q1 = qubit!("1");

        let not_gate = Gate::not();

        let res = not_gate.apply(&q0);
        assert_eq!(res, q1);
    }
}
