//! Lab 00-02 — reject PAN-like fields in ledger meta
pub fn meta_safe(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    !(k.contains("pan") || k.contains("cvv") || k.contains("card_number"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok() { assert!(meta_safe("order_id")); }
    #[test]
    fn deny() { assert!(!meta_safe("card_number")); }
}
