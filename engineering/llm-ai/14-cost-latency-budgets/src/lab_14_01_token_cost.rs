//! Lab 14-01 — Token cost
//!
//! **WHY:** Budgets need predictable cost from prompt + completion tokens.
//! **WORKED EXAMPLE:** price = in*rate_in + out*rate_out (micros).
//! **HARD MODE:** Wipe; rebuild estimate_cost_micros.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PriceBook {
    pub input_micros_per_token: u64,
    pub output_micros_per_token: u64,
}

pub fn estimate_cost_micros(book: PriceBook, input_tokens: u64, output_tokens: u64) -> u64 {
    input_tokens
        .saturating_mul(book.input_micros_per_token)
        .saturating_add(output_tokens.saturating_mul(book.output_micros_per_token))
}

pub fn within_budget(cost: u64, budget: u64) -> bool {
    cost <= budget
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_cost() {
        let book = PriceBook {
            input_micros_per_token: 2,
            output_micros_per_token: 10,
        };
        assert_eq!(estimate_cost_micros(book, 100, 50), 200 + 500);
    }

    #[test]
    fn budget_gate() {
        assert!(within_budget(100, 100));
        assert!(!within_budget(101, 100));
    }
}
