//! Lab 03-02 — DIP notifier
//!
//! **WHY:** Depend on abstractions. Swap email/SMS without rewriting order flow.
//! **WORKED EXAMPLE:** Notifier trait; EmailNotifier + SmsNotifier.
//! **HARD MODE:** blank and rebuild.

pub trait Notifier {
    fn notify(&mut self, to: &str, message: &str);
}

#[derive(Debug, Default)]
pub struct EmailNotifier {
    pub sent: Vec<(String, String)>,
}

impl Notifier for EmailNotifier {
    fn notify(&mut self, to: &str, message: &str) {
        self.sent.push((to.to_string(), message.to_string()));
    }
}

#[derive(Debug, Default)]
pub struct SmsNotifier {
    pub sent: Vec<(String, String)>,
}

impl Notifier for SmsNotifier {
    fn notify(&mut self, to: &str, message: &str) {
        self.sent.push((to.to_string(), format!("SMS:{message}")));
    }
}

pub struct Checkout<N: Notifier> {
    pub notifier: N,
}

impl<N: Notifier> Checkout<N> {
    pub fn complete(&mut self, email: &str, order_id: &str) {
        self.notifier.notify(email, &format!("order {order_id} placed"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_notifier() {
        let mut c = Checkout { notifier: EmailNotifier::default() };
        c.complete("a@b.co", "o9");
        assert_eq!(c.notifier.sent, vec![("a@b.co".into(), "order o9 placed".into())]);
    }

    #[test]
    fn sms_swap() {
        let mut c = Checkout { notifier: SmsNotifier::default() };
        c.complete("+1", "o9");
        assert!(c.notifier.sent[0].1.starts_with("SMS:"));
    }
}
