//! Lab 12-02 — Example contract
//!
//! **WHY:** Cargo examples are consumer docs. Treat them as named contracts with
//! required symbols / steps so CI can assert they stay truthful.
//! **WORKED EXAMPLE:** ExampleContract checklist verification.
//! **HARD MODE:** rebuild; require at least one assert step.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleContract {
    pub name: String,
    pub required_symbols: Vec<String>,
    pub steps: Vec<String>,
}

pub fn verify(example_src: &str, contract: &ExampleContract) -> Result<(), Vec<String>> {
    let mut missing = Vec::new();
    for sym in &contract.required_symbols {
        if !example_src.contains(sym) {
            missing.push(format!("symbol:{sym}"));
        }
    }
    for step in &contract.steps {
        if !example_src.contains(step) {
            missing.push(format!("step:{step}"));
        }
    }
    if !contract.steps.iter().any(|s| s.contains("assert")) {
        missing.push("policy:need_assert_step".into());
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_holds() {
        let src = r#"
            use acme_sdk::Client;
            let c = Client::new();
            assert_eq!(c.ping(), "pong");
        "#;
        // assert_eq substring matches both assert_eq! and assert_eq
        let c = ExampleContract {
            name: "ping".into(),
            required_symbols: vec!["Client".into(), "ping".into()],
            steps: vec!["Client::new".into(), "assert_eq".into()],
        };
        assert!(verify(src, &c).is_ok());
    }

    #[test]
    fn fails_without_assert_policy() {
        let src = "use acme_sdk::Client; Client::new();";
        let c = ExampleContract {
            name: "weak".into(),
            required_symbols: vec!["Client".into()],
            steps: vec!["Client::new".into()],
        };
        let err = verify(src, &c).unwrap_err();
        assert!(err.iter().any(|e| e.contains("need_assert")));
    }
}
