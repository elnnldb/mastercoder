//! Lab 03-01 — Min stack
//!
//! **Why this matters:** Tracking extrema under push/pop needs either extra structure or
//! amortized recomputation. A parallel min-stack makes `get_min` O(1) without scanning.
//!
//! **Worked example:** Push -2,0,-3 → mins [-2,-2,-3]. Pop removes -3; min returns to -2.
//!
//! **Complexity:** All ops `O(1)` time, `O(n)` space for the auxiliary stack.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

#[derive(Default)]
pub struct MinStack {
    data: Vec<i32>,
    mins: Vec<i32>,
}

impl MinStack {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            mins: Vec::new(),
        }
    }

    pub fn push(&mut self, val: i32) {
        self.data.push(val);
        let new_min = self.mins.last().copied().map_or(val, |m| m.min(val));
        self.mins.push(new_min);
    }

    pub fn pop(&mut self) {
        self.data.pop();
        self.mins.pop();
    }

    pub fn top(&self) -> i32 {
        *self.data.last().expect("pop on empty")
    }

    pub fn get_min(&self) -> i32 {
        *self.mins.last().expect("empty stack")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_ops() {
        let mut s = MinStack::new();
        s.push(-2);
        s.push(0);
        s.push(-3);
        assert_eq!(s.get_min(), -3);
        s.pop();
        assert_eq!(s.top(), 0);
        assert_eq!(s.get_min(), -2);
    }
}