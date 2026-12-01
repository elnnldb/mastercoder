//! Adversarial unbounded queue and missing-drain shutdown gates.

pub fn reject_unbounded(pending: u32, max: u32) -> bool {
    pending > max
}

pub fn stale_generation(observed: u32, live: u32) -> bool {
    observed != live
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unbounded() {
        assert!(reject_unbounded(9_000, 1_000));
        assert!(!reject_unbounded(10, 1_000));
    }

    #[test]
    fn stale_gen() {
        assert!(stale_generation(1, 2));
        assert!(!stale_generation(2, 2));
    }
}
