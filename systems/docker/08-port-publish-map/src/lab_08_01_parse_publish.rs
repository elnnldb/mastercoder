pub fn parse_publish(s: &str) -> Option<(u16, u16, &str)> {
    let (ports, proto) = match s.rsplit_once('/') {
        Some((p, pr)) => (p, pr),
        None => (s, "tcp"),
    };
    if proto != "tcp" && proto != "udp" {
        return None;
    }
    let (h, c) = ports.split_once(':')?;
    let hp: u16 = h.parse().ok()?;
    let cp: u16 = c.parse().ok()?;
    if hp == 0 || cp == 0 {
        return None;
    }
    Some((hp, cp, proto))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert_eq!(parse_publish("8080:80/tcp"), Some((8080, 80, "tcp"))); }
    #[test]
    fn n() { assert!(parse_publish("0:80").is_none()); }
}
