//! Lab 12-01 — Newtype + builder
//!
//! # Learn the hard way
//!
//! Newtypes make illegal IDs unrepresentable at call sites.
//! Builders gather required fields — `build` fails closed if anything missing.

#[derive(Debug, PartialEq, Clone)]
pub struct UserId(pub u64);

#[derive(Debug, PartialEq)]
pub struct User {
    pub id: UserId,
    pub name: String,
    pub email: String,
}

pub struct UserBuilder {
    id: Option<u64>,
    name: Option<String>,
    email: Option<String>,
}

impl UserBuilder {
    pub fn new() -> Self {
        UserBuilder {
            id: None,
            name: None,
            email: None,
        }
    }
    pub fn id(mut self, id: u64) -> Self {
        self.id = Some(id);
        self
    }
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }
    pub fn build(self) -> Result<User, &'static str> {
        Ok(User {
            id: UserId(self.id.ok_or("missing id")?),
            name: self.name.ok_or("missing name")?,
            email: self.email.ok_or("missing email")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds() {
        let u = UserBuilder::new()
            .id(1)
            .name("Ada")
            .email("ada@ex.com")
            .build()
            .unwrap();
        assert_eq!(u.id, UserId(1));
        assert_eq!(u.name, "Ada");
        assert!(UserBuilder::new().build().is_err());
    }
}
