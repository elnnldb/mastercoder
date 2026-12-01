//! Lab 07-02 — Missing authz check detection (policy data)
//!
//! **WHY:** Compare required endpoints against the policy matrix to surface coverage gaps.
//! **WORKED EXAMPLE:** endpoints that have zero roles allowed → missing check.
//! **HARD MODE:** Wipe; rebuild gap detector.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use super::lab_07_01_role_matrix::{EndpointKey, PolicyMatrix, Role};

pub fn endpoints_with_no_role(matrix: &PolicyMatrix, endpoints: &[EndpointKey]) -> Vec<EndpointKey> {
    endpoints
        .iter()
        .filter(|ep| {
            let any = matrix
                .allowed
                .iter()
                .any(|(_, key)| key == *ep);
            !any
        })
        .cloned()
        .collect()
}

pub fn role_missing_required(
    matrix: &PolicyMatrix,
    role: &Role,
    required: &[EndpointKey],
) -> Vec<EndpointKey> {
    required
        .iter()
        .filter(|ep| !matrix.allows(role, ep))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::lab_07_01_role_matrix::sample_matrix;
    use super::*;

    #[test]
    fn finds_uncovered_endpoint() {
        let m = sample_matrix();
        let eps = vec![
            EndpointKey {
                method: "GET".into(),
                path: "/users".into(),
            },
            EndpointKey {
                method: "DELETE".into(),
                path: "/users/{id}".into(),
            },
        ];
        let gaps = endpoints_with_no_role(&m, &eps);
        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0].path, "/users/{id}");
    }

    #[test]
    fn user_missing_admin_only() {
        let m = sample_matrix();
        let required = vec![EndpointKey {
            method: "PUT".into(),
            path: "/users/{id}/role".into(),
        }];
        let gaps = role_missing_required(&m, &Role("user".into()), &required);
        assert_eq!(gaps.len(), 1);
    }
}
