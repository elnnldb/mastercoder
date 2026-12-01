//! Lab 18-02 — LDAP group to role mapping
//!
//! **WHY:** Directory groups are the enterprise role source of truth.
//! **WORKED EXAMPLE:** cn=admins → role admin.
//! **HARD MODE:** Wipe; nested group expansion sketch.

use std::collections::HashMap;

pub fn roles_for(groups: &[String], map: &HashMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for g in groups {
        if let Some(r) = map.get(g) {
            if !out.contains(r) {
                out.push(r.clone());
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_admin() {
        let mut map = HashMap::new();
        map.insert("cn=admins,dc=ex,dc=com".into(), "admin".into());
        map.insert("cn=readers,dc=ex,dc=com".into(), "reader".into());
        let roles = roles_for(
            &["cn=admins,dc=ex,dc=com".into(), "cn=other".into()],
            &map,
        );
        assert_eq!(roles, vec!["admin".to_string()]);
    }
}
