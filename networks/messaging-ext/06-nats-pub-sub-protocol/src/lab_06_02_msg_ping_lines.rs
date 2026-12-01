//! Lab 06-02 — NATS MSG / PING lines
//!
//! **WHY:** Servers deliver MSG; PING/PONG keepalives maintain liveness.
//! **WORKED EXAMPLE:** Parse MSG header line; recognize PING/PONG.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerLine {
    Msg {
        subject: String,
        sid: String,
        reply_to: Option<String>,
        size: usize,
    },
    Ping,
    Pong,
}

pub fn parse_server_line(line: &str) -> Option<ServerLine> {
    let line = line.trim_end_matches(['\r', '\n']);
    let mut parts = line.split_whitespace();
    match parts.next()? {
        "PING" => Some(ServerLine::Ping),
        "PONG" => Some(ServerLine::Pong),
        "MSG" => {
            let subject = parts.next()?.to_string();
            let sid = parts.next()?.to_string();
            let a = parts.next()?.to_string();
            match parts.next() {
                Some(size_s) => {
                    let size: usize = size_s.parse().ok()?;
                    Some(ServerLine::Msg {
                        subject,
                        sid,
                        reply_to: Some(a),
                        size,
                    })
                }
                None => {
                    let size: usize = a.parse().ok()?;
                    Some(ServerLine::Msg {
                        subject,
                        sid,
                        reply_to: None,
                        size,
                    })
                }
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_msg_and_ping() {
        let m = parse_server_line("MSG orders 1 5\r\n").unwrap();
        assert_eq!(
            m,
            ServerLine::Msg {
                subject: "orders".into(),
                sid: "1".into(),
                reply_to: None,
                size: 5
            }
        );
        assert_eq!(parse_server_line("PING"), Some(ServerLine::Ping));
        assert_eq!(parse_server_line("PONG\n"), Some(ServerLine::Pong));
    }

    #[test]
    fn parses_msg_with_reply() {
        let m = parse_server_line("MSG orders 1 INBOX.x 4").unwrap();
        assert!(matches!(
            m,
            ServerLine::Msg {
                reply_to: Some(ref r),
                size: 4,
                ..
            } if r == "INBOX.x"
        ));
    }
}
