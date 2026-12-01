//! Lab 10-01 — ACME order status FSM slice (RFC 8555)
//!
//! **WHY:** Issuing before `valid` challenge state creates bogus certs.
//! **HARD MODE:** Wipe; rebuild `order_may_finalize`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    Pending,
    Ready,
    Processing,
    Valid,
    Invalid,
}

pub fn parse_order_status(s: &str) -> Option<OrderStatus> {
    match s {
        "pending" => Some(OrderStatus::Pending),
        "ready" => Some(OrderStatus::Ready),
        "processing" => Some(OrderStatus::Processing),
        "valid" => Some(OrderStatus::Valid),
        "invalid" => Some(OrderStatus::Invalid),
        _ => None,
    }
}

pub fn order_may_finalize(s: OrderStatus) -> bool {
    matches!(s, OrderStatus::Ready | OrderStatus::Valid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_ok() {
        assert!(order_may_finalize(OrderStatus::Ready));
        assert!(!order_may_finalize(OrderStatus::Pending));
    }
}
