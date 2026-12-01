//! Publish routing + consume ack/nack host façade.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Msg { pub id: u64, pub rk: String, pub body: String, pub acked: bool }

#[derive(Debug, Default)]
pub struct Broker { pub q: Vec<Msg>, pub next: u64 }

impl Broker {
    pub fn publish(&mut self, rk: &str, body: &str) -> Result<u64, &'static str> {
        if rk.is_empty() || body.is_empty() { return Err("empty"); }
        self.next += 1;
        let id = self.next;
        self.q.push(Msg { id, rk: rk.into(), body: body.into(), acked: false });
        Ok(id)
    }
    pub fn consume(&mut self, rk: &str) -> Result<u64, &'static str> {
        self.q.iter().find(|m| m.rk == rk && !m.acked).map(|m| m.id).ok_or("empty-queue")
    }
    pub fn ack(&mut self, id: u64) -> Result<(), &'static str> {
        let m = self.q.iter_mut().find(|m| m.id == id).ok_or("unknown")?;
        if m.acked { return Err("already"); }
        m.acked = true;
        Ok(())
    }
    pub fn nack_requeue(&mut self, id: u64) -> Result<(), &'static str> {
        let m = self.q.iter_mut().find(|m| m.id == id).ok_or("unknown")?;
        if m.acked { return Err("already"); }
        Ok(()) // stays unacked
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ack_path() {
        let mut b = Broker::default();
        let id = b.publish("orders", "x").unwrap();
        assert_eq!(b.consume("orders").unwrap(), id);
        b.ack(id).unwrap();
        assert_eq!(b.consume("orders"), Err("empty-queue"));
    }
}
