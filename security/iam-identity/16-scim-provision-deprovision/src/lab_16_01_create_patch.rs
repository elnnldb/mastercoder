//! Lab 16-01 — SCIM create + patch
//!
//! **WHY:** Provisioning must create a user then allow attribute patches.
//! **WORKED EXAMPLE:** ScimUser create + patch active/display.
//! **HARD MODE:** Wipe; rebuild create_user / patch_user.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScimUser {
    pub id: String,
    pub user_name: String,
    pub display_name: String,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patch {
    pub display_name: Option<String>,
    pub active: Option<bool>,
}

pub fn create_user(id: &str, user_name: &str, display_name: &str) -> Result<ScimUser, &'static str> {
    if id.trim().is_empty() || user_name.trim().is_empty() {
        return Err("missing_required");
    }
    Ok(ScimUser {
        id: id.to_string(),
        user_name: user_name.to_string(),
        display_name: display_name.to_string(),
        active: true,
    })
}

pub fn patch_user(user: &mut ScimUser, patch: Patch) -> Result<(), &'static str> {
    if let Some(d) = patch.display_name {
        if d.trim().is_empty() {
            return Err("empty_display");
        }
        user.display_name = d;
    }
    if let Some(a) = patch.active {
        user.active = a;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_and_patch() {
        let mut u = create_user("1", "ada", "Ada").unwrap();
        patch_user(
            &mut u,
            Patch {
                display_name: Some("Ada L.".into()),
                active: Some(false),
            },
        )
        .unwrap();
        assert_eq!(u.display_name, "Ada L.");
        assert!(!u.active);
    }
}
