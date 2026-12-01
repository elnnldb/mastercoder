//! Lab 01-01 — atomic balanced post
#[derive(Clone)]
pub struct Line { pub account: String, pub debit: i64, pub credit: i64 }
pub fn post(lines: &[Line]) -> Result<(), &'static str> {
    if lines.is_empty() { return Err("empty"); }
    let d: i64 = lines.iter().map(|l| l.debit).sum();
    let c: i64 = lines.iter().map(|l| l.credit).sum();
    if d != c { return Err("unbalanced"); }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok() {
        assert!(post(&[Line{account:"cash".into(),debit:5,credit:0}, Line{account:"rev".into(),debit:0,credit:5}]).is_ok());
    }
    #[test]
    fn unbalanced() {
        assert!(post(&[Line{account:"cash".into(),debit:5,credit:0}]).is_err());
    }
}
