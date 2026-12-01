//! Lab 13-02 — Binding subject
//!
//! **WHY:** RoleBinding grants a Role to subjects (User/Group/ServiceAccount).
//! **WORKED EXAMPLE:** Resolve whether a subject is bound to an allowing role.
//! **HARD MODE:** Wipe; rebuild binding check.

use crate::lab_13_01_role_rules::{role_allows, PolicyRule};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubjectKind {
    User,
    Group,
    ServiceAccount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub kind: SubjectKind,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleBinding {
    pub role_name: String,
    pub subjects: Vec<Subject>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    pub name: String,
    pub rules: Vec<PolicyRule>,
}

pub fn subject_bound(binding: &RoleBinding, subject: &Subject) -> bool {
    binding.subjects.iter().any(|s| s == subject)
}

pub fn authorize(
    roles: &[Role],
    bindings: &[RoleBinding],
    subject: &Subject,
    verb: &str,
    resource: &str,
) -> bool {
    for b in bindings {
        if !subject_bound(b, subject) {
            continue;
        }
        if let Some(role) = roles.iter().find(|r| r.name == b.role_name) {
            if role_allows(&role.rules, verb, resource) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bound_subject_gets_verbs() {
        let roles = vec![Role {
            name: "pod-reader".into(),
            rules: vec![PolicyRule {
                resources: vec!["pods".into()],
                verbs: vec!["get".into()],
            }],
        }];
        let alice = Subject {
            kind: SubjectKind::User,
            name: "alice".into(),
        };
        let bindings = vec![RoleBinding {
            role_name: "pod-reader".into(),
            subjects: vec![alice.clone()],
        }];
        assert!(authorize(&roles, &bindings, &alice, "get", "pods"));
        assert!(!authorize(&roles, &bindings, &alice, "delete", "pods"));
        let bob = Subject {
            kind: SubjectKind::User,
            name: "bob".into(),
        };
        assert!(!authorize(&roles, &bindings, &bob, "get", "pods"));
    }
}
