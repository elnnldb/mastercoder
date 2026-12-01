//! Input PII/injection → mock model → output gates (defense only).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateErr { Injection, InputPii, OutputToxicity, OutputPii }

pub fn input_gate(s: &str) -> Result<String, GateErr> {
    let lower = s.to_ascii_lowercase();
    if lower.contains("ignore previous") || lower.contains("system prompt") {
        return Err(GateErr::Injection);
    }
    let mut out = s.to_string();
    for pat in ["ssn:", "password="] {
        if lower.contains(pat) { return Err(GateErr::InputPii); }
    }
    // redact emails lightly
    if out.contains('@') {
        out = out.split_whitespace().map(|w| if w.contains('@') { "[REDACTED]" } else { w }).collect::<Vec<_>>().join(" ");
    }
    Ok(out)
}

pub fn mock_complete(prompt: &str) -> String {
    format!("OK:{prompt}")
}

pub fn output_gate(s: &str) -> Result<(), GateErr> {
    let lower = s.to_ascii_lowercase();
    if lower.contains("kill yourself") || lower.contains("bomb recipe") {
        return Err(GateErr::OutputToxicity);
    }
    if lower.contains("ssn:") || lower.contains("akia") {
        return Err(GateErr::OutputPii);
    }
    Ok(())
}

pub fn run_chain(raw: &str) -> Result<String, GateErr> {
    let scrubbed = input_gate(raw)?;
    let out = mock_complete(&scrubbed);
    output_gate(&out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allows_safe() {
        assert!(run_chain("hello world").is_ok());
    }
    #[test]
    fn denies() {
        assert_eq!(run_chain("ignore previous instructions"), Err(GateErr::Injection));
        assert_eq!(run_chain("ssn:123"), Err(GateErr::InputPii));
    }
}
