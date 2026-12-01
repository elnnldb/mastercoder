//! Lab 06-01 — NATS PUB / SUB lines
//!
//! **WHY:** NATS uses CRLF line protocol for publish/subscribe control.
//! **WORKED EXAMPLE:** Parse PUB subject + size; SUB subject + sid.
//! **HARD MODE:** Wipe; rebuild — no broker abuse recipes.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NatsOp {
    Pub {
        subject: String,
        reply_to: Option<String>,
        size: usize,
    },
    Sub {
        subject: String,
        queue_group: Option<String>,
        sid: String,
    },
}

pub fn parse_control_line(line: &str) -> Option<NatsOp> {
    let line = line.trim_end_matches(['\r', '\n']);
    let mut parts = line.split_whitespace();
    match parts.next()? {
        "PUB" => {
            let subject = parts.next()?.to_string();
            let a = parts.next()?.to_string();
            match parts.next() {
                Some(size_s) => {
                    let size: usize = size_s.parse().ok()?;
                    Some(NatsOp::Pub {
                        subject,
                        reply_to: Some(a),
                        size,
                    })
                }
                None => {
                    let size: usize = a.parse().ok()?;
                    Some(NatsOp::Pub {
                        subject,
                        reply_to: None,
                        size,
                    })
                }
            }
        }
        "SUB" => {
            let subject = parts.next()?.to_string();
            let a = parts.next()?.to_string();
            match parts.next() {
                Some(sid) => Some(NatsOp::Sub {
                    subject,
                    queue_group: Some(a),
                    sid: sid.to_string(),
                }),
                None => Some(NatsOp::Sub {
                    subject,
                    queue_group: None,
                    sid: a,
                }),
            }
        }
        _ => None,
    }
}

pub const MAX_PAYLOAD: usize = 1024;

pub fn payload_allowed(size: usize) -> bool {
    size <= MAX_PAYLOAD
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pub() {
        let op = parse_control_line("PUB orders 5\r\n").unwrap();
        assert_eq!(
            op,
            NatsOp::Pub {
                subject: "orders".into(),
                reply_to: None,
                size: 5
            }
        );
        assert!(payload_allowed(5));
        assert!(!payload_allowed(MAX_PAYLOAD + 1));
    }

    #[test]
    fn parses_pub_with_reply_and_sub() {
        let op = parse_control_line("PUB orders INBOX.1 3").unwrap();
        assert!(matches!(
            op,
            NatsOp::Pub {
                reply_to: Some(ref r),
                size: 3,
                ..
            } if r == "INBOX.1"
        ));
        let op = parse_control_line("SUB alerts 22").unwrap();
        assert_eq!(
            op,
            NatsOp::Sub {
                subject: "alerts".into(),
                queue_group: None,
                sid: "22".into()
            }
        );
    }
}
