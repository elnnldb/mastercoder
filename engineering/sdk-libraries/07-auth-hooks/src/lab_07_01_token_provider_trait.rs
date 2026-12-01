//! Lab 07-01 — Token provider trait
//!
//! **WHY:** Auth must be pluggable (static, refresh, vault) without baking secrets
//! into the SDK core.
//! **WORKED EXAMPLE:** TokenProvider trait + static + refreshing providers.
//! **HARD MODE:** rebuild; never log raw tokens in Display.

pub trait TokenProvider {
    fn token(&mut self) -> Result<String, String>;
}

pub struct StaticToken(pub String);
impl TokenProvider for StaticToken {
    fn token(&mut self) -> Result<String, String> {
        if self.0.is_empty() {
            Err("empty token".into())
        } else {
            Ok(self.0.clone())
        }
    }
}

pub struct RefreshingToken {
    pub current: String,
    pub refresh_count: u32,
    pub max_refresh: u32,
}

impl TokenProvider for RefreshingToken {
    fn token(&mut self) -> Result<String, String> {
        if self.current.ends_with("-expired") {
            if self.refresh_count >= self.max_refresh {
                return Err("refresh exhausted".into());
            }
            self.refresh_count += 1;
            self.current = format!("tok-{}", self.refresh_count);
        }
        Ok(self.current.clone())
    }
}

pub fn redact(token: &str) -> String {
    if token.len() <= 4 {
        "****".into()
    } else {
        format!("{}…", &token[..2])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_ok() {
        let mut p = StaticToken("secret".into());
        assert_eq!(p.token().unwrap(), "secret");
        assert_eq!(redact("secret"), "se…");
    }

    #[test]
    fn refresh_path() {
        let mut p = RefreshingToken {
            current: "old-expired".into(),
            refresh_count: 0,
            max_refresh: 2,
        };
        assert_eq!(p.token().unwrap(), "tok-1");
        p.current = "tok-1-expired".into();
        assert_eq!(p.token().unwrap(), "tok-2");
    }
}
