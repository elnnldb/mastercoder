//! Lab 07-01 — BOLA / BFLA / mass-assignment deny gates
//! Failure modes: bola-object-mismatch · bfla-role · mass-assign-denied · empty-object · empty-role

/// API1 — Broken Object Level Authorization: object must belong to subject.
pub fn gate_bola(subject_id: &str, object_owner_id: &str, object_id: &str) -> Result<(), &'static str> {
    if object_id.trim().is_empty() {
        return Err("empty-object");
    }
    if subject_id.trim().is_empty() {
        return Err("empty-subject");
    }
    if subject_id != object_owner_id {
        return Err("bola-object-mismatch");
    }
    Ok(())
}

/// API5 — Broken Function Level Authorization: role must allow the operation.
pub fn gate_bfla(role: &str, operation: &str) -> Result<(), &'static str> {
    if role.trim().is_empty() {
        return Err("empty-role");
    }
    if operation.trim().is_empty() {
        return Err("empty-operation");
    }
    match (role, operation) {
        ("admin", _) => Ok(()),
        ("user", "read") | ("user", "write-own") => Ok(()),
        ("user", "admin-delete" | "admin-list-all" | "impersonate") => Err("bfla-role"),
        ("guest", "read") => Ok(()),
        ("guest", _) => Err("bfla-role"),
        _ => Err("bfla-role"),
    }
}

const MASS_ASSIGN_DENY: &[&str] = &["role", "is_admin", "balance", "verified", "owner_id"];

/// API6-style — mass assignment: reject deny-listed fields from client patches.
pub fn gate_mass_assignment(fields: &[&str]) -> Result<(), &'static str> {
    if fields.is_empty() {
        return Err("empty-fields");
    }
    for f in fields {
        if f.is_empty() {
            return Err("empty-field-name");
        }
        if MASS_ASSIGN_DENY.contains(f) {
            return Err("mass-assign-denied");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bola_and_bfla() {
        assert!(gate_bola("u1", "u1", "obj-9").is_ok());
        assert_eq!(
            gate_bola("u1", "u2", "obj-9"),
            Err("bola-object-mismatch")
        );
        assert!(gate_bfla("user", "read").is_ok());
        assert_eq!(gate_bfla("user", "admin-delete"), Err("bfla-role"));
        assert_eq!(gate_bfla("", "read"), Err("empty-role"));
    }

    #[test]
    fn mass_assignment() {
        assert!(gate_mass_assignment(&["display_name", "bio"]).is_ok());
        assert_eq!(
            gate_mass_assignment(&["display_name", "role"]),
            Err("mass-assign-denied")
        );
        assert_eq!(gate_mass_assignment(&[]), Err("empty-fields"));
    }
}
