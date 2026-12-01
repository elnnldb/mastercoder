//! Lab 04-01 — Ports & adapters
//!
//! **WHY:** Domain stays pure. Ports are interfaces; adapters talk to the world.
//! **WORKED EXAMPLE:** OrderPort + InMemoryAdapter + use case.
//! **HARD MODE:** blank and rebuild.

use std::collections::HashMap;

pub trait OrderPort {
    fn create(&mut self, sku: &str, qty: i64) -> String;
    fn get_qty(&self, order_id: &str) -> Option<i64>;
}

#[derive(Debug, Default)]
pub struct InMemoryOrderAdapter {
    data: HashMap<String, (String, i64)>,
    n: u64,
}

impl OrderPort for InMemoryOrderAdapter {
    fn create(&mut self, sku: &str, qty: i64) -> String {
        self.n += 1;
        let oid = format!("ord-{}", self.n);
        self.data.insert(oid.clone(), (sku.to_string(), qty));
        oid
    }

    fn get_qty(&self, order_id: &str) -> Option<i64> {
        self.data.get(order_id).map(|(_, q)| *q)
    }
}

pub struct CreateOrderUseCase<P: OrderPort> {
    pub port: P,
}

impl<P: OrderPort> CreateOrderUseCase<P> {
    pub fn execute(&mut self, sku: &str, qty: i64) -> Result<String, &'static str> {
        if qty <= 0 {
            return Err("qty");
        }
        Ok(self.port.create(sku, qty))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create() {
        let mut uc = CreateOrderUseCase { port: InMemoryOrderAdapter::default() };
        let oid = uc.execute("sku", 3).unwrap();
        assert!(oid.starts_with("ord-"));
    }

    #[test]
    fn bad_qty() {
        let mut uc = CreateOrderUseCase { port: InMemoryOrderAdapter::default() };
        assert!(uc.execute("sku", 0).is_err());
    }
}
