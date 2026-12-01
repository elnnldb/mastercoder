//! Lab 02-01 — chart lookup
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcctType { Asset, Liability, Equity, Revenue, Expense }
pub struct Chart<'a> { pub rows: &'a [(&'a str, AcctType)] }
pub fn get<'a>(c: &Chart<'a>, code: &str) -> Option<AcctType> {
    c.rows.iter().find(|(k,_)| *k==code).map(|(_,t)| *t)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hit() {
        let c=Chart{rows:&[("1000", AcctType::Asset)]};
        assert_eq!(get(&c,"1000"), Some(AcctType::Asset));
    }
    #[test]
    fn miss() {
        let c=Chart{rows:&[("1000", AcctType::Asset)]};
        assert!(get(&c,"9999").is_none());
    }
}
