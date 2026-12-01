//! Token cost estimate + latency deadline abort.

#[derive(Debug, Clone)]
pub struct PriceBook { pub in_per_1k: f64, pub out_per_1k: f64 }

pub fn estimate_tokens(chars: usize) -> u32 {
    ((chars + 3) / 4) as u32
}

pub fn cost_usd(inp: u32, out: u32, book: &PriceBook) -> f64 {
    (inp as f64 / 1000.0) * book.in_per_1k + (out as f64 / 1000.0) * book.out_per_1k
}

pub fn budget_ok(cost: f64, budget: f64) -> Result<(), &'static str> {
    if budget <= 0.0 { return Err("zero-budget"); }
    if cost > budget { Err("over-budget") } else { Ok(()) }
}

pub fn deadline_ok(started_ms: u64, now_ms: u64, deadline_ms: u64) -> Result<(), &'static str> {
    if deadline_ms == 0 { return Err("zero-deadline"); }
    if now_ms.saturating_sub(started_ms) > deadline_ms { Err("timeout") } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gates() {
        let book = PriceBook { in_per_1k: 0.01, out_per_1k: 0.03 };
        let c = cost_usd(1000, 500, &book);
        assert!(budget_ok(c, 1.0).is_ok());
        assert_eq!(budget_ok(c, 0.001), Err("over-budget"));
        assert_eq!(deadline_ok(0, 200, 100), Err("timeout"));
        assert_eq!(estimate_tokens(8), 2);
    }
}
