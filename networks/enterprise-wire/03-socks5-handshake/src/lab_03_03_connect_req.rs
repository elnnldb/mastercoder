//! Lab 03-03 — SOCKS5 CONNECT request (RFC 1928)
//!
//! **WHY:** ATYP mishandling skips the port and mis-routes egress.
//! **WORKED EXAMPLE:** Parse IPv4 and domain CONNECT; reject unknown ATYP.
//! **HARD MODE:** Wipe; rebuild `parse_connect`.
//! DEFENSIVE / host façade only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectReq {
    pub cmd: u8,
    pub atyp: u8,
    pub host: String,
    pub port: u16,
}

pub fn parse_connect(buf: &[u8]) -> Result<ConnectReq, &'static str> {
    if buf.len() < 4 {
        return Err("short");
    }
    if buf[0] != 0x05 {
        return Err("bad-ver");
    }
    let cmd = buf[1];
    if cmd != 0x01 {
        return Err("cmd"); // CONNECT only in this lab
    }
    let atyp = buf[3];
    let (host, port_off) = match atyp {
        0x01 => {
            if buf.len() < 10 {
                return Err("short-v4");
            }
            (
                format!("{}.{}.{}.{}", buf[4], buf[5], buf[6], buf[7]),
                8usize,
            )
        }
        0x03 => {
            if buf.len() < 5 {
                return Err("short-dom");
            }
            let n = buf[4] as usize;
            if n == 0 || buf.len() < 5 + n + 2 {
                return Err("short-dom-body");
            }
            let name = std::str::from_utf8(&buf[5..5 + n]).map_err(|_| "utf8")?;
            if name.contains('/') || name.contains(' ') {
                return Err("bad-name");
            }
            (name.to_string(), 5 + n)
        }
        _ => return Err("atyp"),
    };
    if buf.len() < port_off + 2 {
        return Err("short-port");
    }
    let port = u16::from_be_bytes([buf[port_off], buf[port_off + 1]]);
    if port == 0 {
        return Err("port");
    }
    Ok(ConnectReq {
        cmd,
        atyp,
        host,
        port,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv4_connect() {
        let buf = [0x05, 0x01, 0x00, 0x01, 10, 0, 0, 1, 0x01, 0xBB];
        let c = parse_connect(&buf).unwrap();
        assert_eq!(c.host, "10.0.0.1");
        assert_eq!(c.port, 443);
    }

    #[test]
    fn domain_connect() {
        let mut buf = vec![0x05, 0x01, 0x00, 0x03, 6];
        buf.extend_from_slice(b"ex.com");
        buf.extend_from_slice(&[0x00, 0x50]);
        let c = parse_connect(&buf).unwrap();
        assert_eq!(c.host, "ex.com");
        assert_eq!(c.port, 80);
    }

    #[test]
    fn fail_closed() {
        assert_eq!(parse_connect(&[0x05, 0x02, 0x00, 0x01]), Err("cmd"));
        assert_eq!(parse_connect(&[0x05, 0x01, 0x00, 0x04]), Err("atyp"));
    }
}
