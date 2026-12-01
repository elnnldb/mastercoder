//! Lab 15-02 — Self-service catalog
//!
//! **WHY:** Tickets don't scale. Self-service entries expose actions + docs + cost.
//! **WORKED EXAMPLE:** request env; estimate cost; track fulfillment state.
//! **HARD MODE:** blank and rebuild.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestState { Open, Fulfilled, Rejected }

#[derive(Debug, Clone)]
pub struct CatalogItem {
    pub id: String,
    pub title: String,
    pub cost_units: i64,
    pub docs_url: String,
}

#[derive(Debug, Clone)]
pub struct ServiceRequest {
    pub item_id: String,
    pub requester: String,
    pub state: RequestState,
}

#[derive(Debug, Default)]
pub struct Catalog {
    pub items: HashMap<String, CatalogItem>,
    pub requests: Vec<ServiceRequest>,
}

impl Catalog {
    pub fn add_item(&mut self, item: CatalogItem) {
        self.items.insert(item.id.clone(), item);
    }

    pub fn request(&mut self, item_id: &str, requester: &str) -> Result<usize, &'static str> {
        if !self.items.contains_key(item_id) {
            return Err("missing item");
        }
        self.requests.push(ServiceRequest {
            item_id: item_id.into(),
            requester: requester.into(),
            state: RequestState::Open,
        });
        Ok(self.requests.len() - 1)
    }

    pub fn fulfill(&mut self, idx: usize) {
        self.requests[idx].state = RequestState::Fulfilled;
    }

    pub fn estimate_cost(&self, item_id: &str, qty: i64) -> Option<i64> {
        self.items.get(item_id).map(|i| i.cost_units * qty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog() {
        let mut c = Catalog::default();
        c.add_item(CatalogItem {
            id: "env".into(),
            title: "Dev env".into(),
            cost_units: 3,
            docs_url: "/docs/env".into(),
        });
        let idx = c.request("env", "dev").unwrap();
        assert_eq!(c.requests[idx].state, RequestState::Open);
        assert_eq!(c.estimate_cost("env", 2), Some(6));
        c.fulfill(idx);
        assert_eq!(c.requests[idx].state, RequestState::Fulfilled);
    }
}
