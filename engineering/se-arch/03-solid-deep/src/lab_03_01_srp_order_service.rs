//! Lab 03-01 — SRP order service
//!
//! **WHY:** God services mix pricing, persistence, and email. Split by reason-to-change.
//! **WORKED EXAMPLE:** OrderPricing vs OrderRepository vs OrderNotifier.
//! **HARD MODE:** blank and rebuild.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderLine {
    pub sku: String,
    pub qty: i64,
    pub unit_cents: i64,
}

#[derive(Debug, Default)]
pub struct OrderPricing;

impl OrderPricing {
    pub fn total_cents(&self, lines: &[OrderLine]) -> i64 {
        lines.iter().map(|l| l.qty * l.unit_cents).sum()
    }
}

#[derive(Debug, Default)]
pub struct OrderRepository {
    store: HashMap<String, Vec<OrderLine>>,
}

impl OrderRepository {
    pub fn save(&mut self, order_id: &str, lines: &[OrderLine]) {
        self.store.insert(order_id.to_string(), lines.to_vec());
    }

    pub fn get(&self, order_id: &str) -> Option<&[OrderLine]> {
        self.store.get(order_id).map(|v| v.as_slice())
    }
}

#[derive(Debug)]
pub struct OrderService {
    pub pricing: OrderPricing,
    pub repo: OrderRepository,
}

impl OrderService {
    pub fn new(pricing: OrderPricing, repo: OrderRepository) -> Self {
        Self { pricing, repo }
    }

    pub fn place(&mut self, order_id: &str, lines: &[OrderLine]) -> i64 {
        let total = self.pricing.total_cents(lines);
        self.repo.save(order_id, lines);
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn place_order() {
        let mut svc = OrderService::new(OrderPricing, OrderRepository::default());
        let total = svc.place(
            "o1",
            &[OrderLine { sku: "sku".into(), qty: 2, unit_cents: 500 }],
        );
        assert_eq!(total, 1000);
        assert!(svc.repo.get("o1").is_some());
    }
}
