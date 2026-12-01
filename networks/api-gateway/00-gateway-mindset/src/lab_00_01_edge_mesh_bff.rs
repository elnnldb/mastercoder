//! Lab 00-01 — Edge vs service mesh vs BFF
//!
//! **WHY:** Placement drives which concerns the gateway owns (TLS term, auth, mesh mTLS).
//! **WORKED EXAMPLE:** Classify deployment patterns.
//! **HARD MODE:** Wipe; rebuild classification + ownership checks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    Edge,
    ServiceMesh,
    Bff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Concern {
    TlsTermination,
    ClientAuthn,
    EastWestMtls,
    UiAggregation,
    RateLimitAtEdge,
}

pub fn owns(placement: Placement, concern: Concern) -> bool {
    match (placement, concern) {
        (Placement::Edge, Concern::TlsTermination) => true,
        (Placement::Edge, Concern::ClientAuthn) => true,
        (Placement::Edge, Concern::RateLimitAtEdge) => true,
        (Placement::Edge, Concern::EastWestMtls) => false,
        (Placement::Edge, Concern::UiAggregation) => false,
        (Placement::ServiceMesh, Concern::EastWestMtls) => true,
        (Placement::ServiceMesh, Concern::TlsTermination) => false,
        (Placement::ServiceMesh, Concern::ClientAuthn) => false,
        (Placement::ServiceMesh, Concern::UiAggregation) => false,
        (Placement::ServiceMesh, Concern::RateLimitAtEdge) => false,
        (Placement::Bff, Concern::UiAggregation) => true,
        (Placement::Bff, Concern::ClientAuthn) => true,
        (Placement::Bff, Concern::TlsTermination) => true,
        (Placement::Bff, Concern::EastWestMtls) => false,
        (Placement::Bff, Concern::RateLimitAtEdge) => false,
    }
}

pub fn classify(label: &str) -> Option<Placement> {
    match label {
        "edge" | "ingress" | "api-gateway" => Some(Placement::Edge),
        "mesh" | "sidecar" | "istio" | "linkerd" => Some(Placement::ServiceMesh),
        "bff" | "backend-for-frontend" => Some(Placement::Bff),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_owns_tls_and_client_auth() {
        assert!(owns(Placement::Edge, Concern::TlsTermination));
        assert!(owns(Placement::Edge, Concern::ClientAuthn));
        assert!(!owns(Placement::Edge, Concern::EastWestMtls));
    }

    #[test]
    fn mesh_owns_east_west() {
        assert!(owns(Placement::ServiceMesh, Concern::EastWestMtls));
        assert!(!owns(Placement::ServiceMesh, Concern::UiAggregation));
    }

    #[test]
    fn bff_aggregates_ui() {
        assert!(owns(Placement::Bff, Concern::UiAggregation));
        assert_eq!(classify("bff"), Some(Placement::Bff));
        assert!(classify("unknown").is_none());
    }
}
