//! Lab 10-01 — Short-term turn buffer
//!
//! **WHY:** Scratchpad holds recent turns before compression.
//! **WORKED EXAMPLE:** Ring-like turn buffer with max capacity.
//! **HARD MODE:** Wipe; rebuild TurnBuffer.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnBuffer {
    pub max: usize,
    pub turns: Vec<Turn>,
}

impl TurnBuffer {
    pub fn new(max: usize) -> Self {
        Self {
            max,
            turns: Vec::new(),
        }
    }

    pub fn push(&mut self, turn: Turn) {
        if self.max == 0 {
            return;
        }
        self.turns.push(turn);
        while self.turns.len() > self.max {
            self.turns.remove(0);
        }
    }

    pub fn len(&self) -> usize {
        self.turns.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_oldest() {
        let mut b = TurnBuffer::new(2);
        b.push(Turn {
            role: "user".into(),
            content: "1".into(),
        });
        b.push(Turn {
            role: "assistant".into(),
            content: "2".into(),
        });
        b.push(Turn {
            role: "user".into(),
            content: "3".into(),
        });
        assert_eq!(b.len(), 2);
        assert_eq!(b.turns[0].content, "2");
        assert_eq!(b.turns[1].content, "3");
    }

    #[test]
    fn zero_max() {
        let mut b = TurnBuffer::new(0);
        b.push(Turn {
            role: "user".into(),
            content: "x".into(),
        });
        assert_eq!(b.len(), 0);
    }
}
