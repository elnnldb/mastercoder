//! Lab 13-02 — Concat reject
//!
//! **WHY:** Building SQL via string concatenation with untrusted input is unsafe.
//! **WORKED EXAMPLE:** QueryBuilder rejects Untrusted fragments in SQL text path.
//! **HARD MODE:** Wipe; rebuild push_trusted / reject_untrusted_concat.
//! **SAFETY:** DEFENSE ONLY — teach reject-concat. Never SQLi attack recipes or exploit kits.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fragment {
    Trusted(&'static str),
    Untrusted(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    UntrustedConcat,
}

#[derive(Debug, Default)]
pub struct QueryBuilder {
    parts: Vec<Fragment>,
}

impl QueryBuilder {
    pub fn push_trusted(&mut self, sql: &'static str) {
        self.parts.push(Fragment::Trusted(sql));
    }

    /// Recording untrusted data is fine only as a *parameter slot*, not concatenated SQL.
    pub fn reject_untrusted_concat(&self, frag: &Fragment) -> Result<(), BuildError> {
        match frag {
            Fragment::Trusted(_) => Ok(()),
            Fragment::Untrusted(_) => Err(BuildError::UntrustedConcat),
        }
    }

    pub fn build_sql_text(&self) -> Result<String, BuildError> {
        let mut out = String::new();
        for p in &self.parts {
            self.reject_untrusted_concat(p)?;
            if let Fragment::Trusted(s) = p {
                out.push_str(s);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trusted_builds() {
        let mut b = QueryBuilder::default();
        b.push_trusted("SELECT * FROM users WHERE id = $1");
        assert_eq!(
            b.build_sql_text().unwrap(),
            "SELECT * FROM users WHERE id = $1"
        );
    }

    #[test]
    fn rejects_untrusted_in_sql_path() {
        let b = QueryBuilder::default();
        let evil = Fragment::Untrusted("1 OR 1=1".into());
        assert_eq!(
            b.reject_untrusted_concat(&evil),
            Err(BuildError::UntrustedConcat)
        );
    }

    #[test]
    fn build_fails_if_untrusted_part() {
        let mut b = QueryBuilder::default();
        b.push_trusted("SELECT ");
        b.parts.push(Fragment::Untrusted("*".into()));
        assert_eq!(b.build_sql_text(), Err(BuildError::UntrustedConcat));
    }
}
