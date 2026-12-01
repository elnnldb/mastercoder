//! Lab 07-02 — Auth middleware hook
//!
//! **WHY:** Token providers plug into the request pipeline as Authorization headers.
//! **WORKED EXAMPLE:** AuthHook applies Bearer from a provider.
//! **HARD MODE:** rebuild; fail closed when provider errors.

use std::collections::HashMap;

pub trait TokenProvider {
    fn token(&mut self) -> Result<String, String>;
}

pub struct StaticToken(pub String);
impl TokenProvider for StaticToken {
    fn token(&mut self) -> Result<String, String> {
        Ok(self.0.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub headers: HashMap<String, String>,
}

pub fn apply_bearer<P: TokenProvider>(req: &mut Request, provider: &mut P) -> Result<(), String> {
    let tok = provider.token()?;
    req.headers
        .insert("authorization".into(), format!("Bearer {tok}"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injects_bearer() {
        let mut req = Request {
            headers: HashMap::new(),
        };
        let mut p = StaticToken("abc".into());
        apply_bearer(&mut req, &mut p).unwrap();
        assert_eq!(
            req.headers.get("authorization").map(String::as_str),
            Some("Bearer abc")
        );
    }
}
