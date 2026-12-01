//! Lab 04-02 — Credit-based flow control
//!
//! **WHY:** Credits stop producers before buffers fill — proactive backpressure.
//! **WORKED EXAMPLE:** 2 credits; third send blocked until credit returned.
//! **HARD MODE:** Wipe; model windowed credits; teach TCP-like windows.

pub struct CreditWindow {
    credits: i32,
    pub sent: usize,
}

impl CreditWindow {
    pub fn new(credits: i32) -> Self { Self { credits, sent: 0 } }
    pub fn try_send(&mut self) -> bool {
        if self.credits <= 0 {
            return false;
        }
        self.credits -= 1;
        self.sent += 1;
        true
    }
    pub fn return_credit(&mut self, n: i32) { self.credits += n; }
    pub fn credits(&self) -> i32 { self.credits }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn credits() {
        let mut w = CreditWindow::new(2);
        assert!(w.try_send() && w.try_send());
        assert!(!w.try_send());
        w.return_credit(1);
        assert!(w.try_send());
        assert_eq!(w.sent, 3);
    }
}
