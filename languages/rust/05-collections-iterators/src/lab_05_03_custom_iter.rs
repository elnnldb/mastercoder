//! Lab 05-03 — Custom Iterator
//!
//! # Learn the hard way
//!
//! `next` owns the state machine. Yield `n..1` — never 0. Empty input →
//! immediate `None`. Off-by-one here is how infinite loops ship.

pub struct Countdown {
    pub current: usize,
}

impl Iterator for Countdown {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current == 0 {
            return None;
        }
        let v = self.current;
        self.current -= 1;
        Some(v)
    }
}

pub fn countdown(n: usize) -> Countdown {
    Countdown { current: n }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_down() {
        assert_eq!(countdown(3).collect::<Vec<_>>(), vec![3, 2, 1]);
        assert_eq!(countdown(0).collect::<Vec<_>>(), Vec::<usize>::new());
    }
}
