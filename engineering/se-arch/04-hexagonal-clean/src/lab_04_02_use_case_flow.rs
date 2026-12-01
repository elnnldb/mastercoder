//! Lab 04-02 — Use-case flow
//!
//! **WHY:** Use cases orchestrate ports; they do not embed SQL or HTTP.
//! **WORKED EXAMPLE:** PlaceOrder → inventory reserve → persist → emit event stub.
//! **HARD MODE:** blank and rebuild.

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct InventoryPort {
    pub stock: HashMap<String, i64>,
}

impl InventoryPort {
    pub fn reserve(&mut self, sku: &str, qty: i64) -> bool {
        let cur = self.stock.get(sku).copied().unwrap_or(0);
        if cur < qty {
            return false;
        }
        self.stock.insert(sku.to_string(), cur - qty);
        true
    }
}

#[derive(Debug, Default)]
pub struct OrderStore {
    pub rows: HashMap<String, (String, i64)>,
}

impl OrderStore {
    pub fn save(&mut self, order_id: &str, sku: &str, qty: i64) {
        self.rows.insert(order_id.to_string(), (sku.to_string(), qty));
    }
}

#[derive(Debug, Default)]
pub struct EventLog {
    pub events: Vec<String>,
}

impl EventLog {
    pub fn emit(&mut self, name: &str) {
        self.events.push(name.to_string());
    }
}

pub struct PlaceOrder<'a> {
    pub inv: &'a mut InventoryPort,
    pub store: &'a mut OrderStore,
    pub events: &'a mut EventLog,
}

impl<'a> PlaceOrder<'a> {
    pub fn run(&mut self, order_id: &str, sku: &str, qty: i64) -> bool {
        if !self.inv.reserve(sku, qty) {
            return false;
        }
        self.store.save(order_id, sku, qty);
        self.events.emit("OrderPlaced");
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        let mut inv = InventoryPort { stock: HashMap::from([("sku".into(), 5)]) };
        let mut store = OrderStore::default();
        let mut events = EventLog::default();
        let ok = PlaceOrder { inv: &mut inv, store: &mut store, events: &mut events }.run("o1", "sku", 2);
        assert!(ok);
        assert_eq!(store.rows["o1"].1, 2);
        assert_eq!(events.events, vec!["OrderPlaced".to_string()]);
        assert_eq!(inv.stock["sku"], 3);
    }

    #[test]
    fn stockout() {
        let mut inv = InventoryPort { stock: HashMap::from([("sku".into(), 1)]) };
        let mut store = OrderStore::default();
        let mut events = EventLog::default();
        assert!(!PlaceOrder { inv: &mut inv, store: &mut store, events: &mut events }.run("o1", "sku", 2));
    }
}
