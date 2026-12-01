//! Lab 11-02 — Need-input / done state machine sketch

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    NeedInput,
    NeedOutput,
    Done,
    Error,
}

#[derive(Debug)]
pub struct Stream {
    pub pending: Vec<u8>,
    pub state: State,
    pub remain: usize,
}

impl Stream {
    pub fn start(total: usize) -> Self {
        Self {
            pending: Vec::new(),
            state: if total == 0 {
                State::Done
            } else {
                State::NeedInput
            },
            remain: total,
        }
    }

    pub fn feed(&mut self, data: &[u8]) -> State {
        if self.state == State::Done || self.state == State::Error {
            return self.state;
        }
        let take = data.len().min(self.remain);
        self.pending.extend_from_slice(&data[..take]);
        self.remain -= take;
        self.state = if self.remain == 0 {
            State::Done
        } else {
            State::NeedInput
        };
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feeds_to_done() {
        let mut s = Stream::start(5);
        assert_eq!(s.feed(b"ab"), State::NeedInput);
        assert_eq!(s.feed(b"cde"), State::Done);
        assert_eq!(s.pending, b"abcde");
    }
}
