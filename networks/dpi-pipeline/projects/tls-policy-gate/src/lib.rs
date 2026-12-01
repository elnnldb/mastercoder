//! TLS decrypt policy gate — AUTHORIZED LAB ONLY; fail-closed.

#[derive(Debug, Clone)]
pub struct Policy { pub sni: Vec<String>, pub dest: Vec<String> }

pub fn decrypt_ok(p: &Policy, sni: &str, dest: &str) -> bool {
    p.sni.iter().any(|s| s.eq_ignore_ascii_case(sni)) && p.dest.iter().any(|d| d == dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fail_closed() {
        let p = Policy { sni: vec!["a.lab".into()], dest: vec!["10.0.0.1".into()] };
        assert!(decrypt_ok(&p, "a.lab", "10.0.0.1"));
        assert!(!decrypt_ok(&p, "a.lab", "10.0.0.2"));
        assert!(!decrypt_ok(&p, "b.lab", "10.0.0.1"));
    }
}
