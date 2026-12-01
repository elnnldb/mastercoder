//! Lab 02-02 — QoS 0/1 sketch
//!
//! **WHY:** QoS0 fire-forget; QoS1 at-least-once with PUBACK — duplicates possible.
//! **WORKED EXAMPLE:** QoS1 retries until ack; QoS0 never retries.
//! **HARD MODE:** Wipe; sketch QoS2 handshake; teach when QoS2 is overkill.

pub struct QosClient {
    pub inbox: Vec<Vec<u8>>,
    pub pubacks: usize,
}

impl Default for QosClient {
    fn default() -> Self { Self::new() }
}

impl QosClient {
    pub fn new() -> Self { Self { inbox: Vec::new(), pubacks: 0 } }
    pub fn publish<F: FnMut(&[u8]) -> Result<(), ()>>(
        &mut self,
        payload: &[u8],
        qos: u8,
        mut deliver: F,
        fail_first: bool,
    ) {
        if qos == 0 {
            if deliver(payload).is_ok() {
                self.inbox.push(payload.to_vec());
            }
            return;
        }
        if qos == 1 {
            let mut attempts = 0;
            loop {
                attempts += 1;
                let result = if fail_first && attempts == 1 {
                    Err(())
                } else {
                    deliver(payload)
                };
                match result {
                    Ok(()) => {
                        self.inbox.push(payload.to_vec());
                        self.pubacks += 1;
                        return;
                    }
                    Err(()) => continue,
                }
            }
        }
        panic!("unsupported qos");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qos() {
        let mut c = QosClient::new();
        c.publish(b"a", 0, |_| Ok(()), false);
        assert_eq!(c.pubacks, 0);
        c.publish(b"b", 1, |_| Ok(()), true);
        assert_eq!(c.pubacks, 1);
        assert_eq!(c.inbox.iter().filter(|p| p.as_slice() == b"b").count(), 1);
    }
}

