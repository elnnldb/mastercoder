//! Lab 05-02 — Order aggregate
//!
//! **WHY:** Aggregates enforce invariants. Lines mutate only through the root.
//! **WORKED EXAMPLE:** Order.add_line; cannot add after submit.
//! **HARD MODE:** blank and rebuild.

use crate::lab_05_01_money_vo::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus { Draft, Submitted }

#[derive(Debug, Clone)]
pub struct Line {
    pub sku: String,
    pub qty: i64,
    pub unit: Money,
}

#[derive(Debug)]
pub struct Order {
    pub order_id: String,
    pub status: OrderStatus,
    pub lines: Vec<Line>,
}

impl Order {
    pub fn new(order_id: &str) -> Self {
        Self { order_id: order_id.into(), status: OrderStatus::Draft, lines: vec![] }
    }

    pub fn add_line(&mut self, sku: &str, qty: i64, unit: Money) -> Result<(), &'static str> {
        if self.status != OrderStatus::Draft {
            return Err("immutable after submit");
        }
        if qty <= 0 {
            return Err("qty");
        }
        self.lines.push(Line { sku: sku.into(), qty, unit });
        Ok(())
    }

    pub fn total(&self) -> Result<Money, &'static str> {
        if self.lines.is_empty() {
            return Money::new(0, "USD");
        }
        let cur = self.lines[0].unit.currency().to_string();
        let mut total = Money::new(0, &cur)?;
        for ln in &self.lines {
            let piece = Money::new(ln.unit.cents() * ln.qty, ln.unit.currency())?;
            total = total.add(&piece)?;
        }
        Ok(total)
    }

    pub fn submit(&mut self) -> Result<(), &'static str> {
        if self.lines.is_empty() {
            return Err("empty");
        }
        self.status = OrderStatus::Submitted;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregate() {
        let mut o = Order::new("o1");
        o.add_line("a", 2, Money::new(100, "USD").unwrap()).unwrap();
        o.add_line("b", 1, Money::new(50, "USD").unwrap()).unwrap();
        assert_eq!(o.total().unwrap().cents(), 250);
        o.submit().unwrap();
        assert_eq!(o.status, OrderStatus::Submitted);
        assert!(o.add_line("c", 1, Money::new(1, "USD").unwrap()).is_err());
    }
}
