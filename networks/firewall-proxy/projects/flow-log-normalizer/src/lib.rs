//! Normalize flow logs to 5-tuple + action rows.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowRow {
    pub proto: u8,
    pub src: String,
    pub sport: u16,
    pub dst: String,
    pub dport: u16,
    pub action: String,
}

pub fn parse_line(line: &str) -> Result<FlowRow, &'static str> {
    // proto,src,sport,dst,dport,action
    let parts: Vec<_> = line.trim().split(',').collect();
    if parts.len() != 6 { return Err("field-count"); }
    let proto: u8 = parts[0].parse().map_err(|_| "bad-proto")?;
    let sport: u16 = parts[2].parse().map_err(|_| "bad-sport")?;
    let dport: u16 = parts[4].parse().map_err(|_| "bad-dport")?;
    if parts[1].is_empty() || parts[3].is_empty() { return Err("empty-ip"); }
    let action = parts[5].to_ascii_lowercase();
    if !matches!(action.as_str(), "allow" | "deny" | "drop") { return Err("bad-action"); }
    Ok(FlowRow { proto, src: parts[1].into(), sport, dst: parts[3].into(), dport, action })
}

pub fn normalize_batch(lines: &[&str], max: usize) -> Result<Vec<FlowRow>, &'static str> {
    if max == 0 { return Err("zero-max"); }
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if i >= max { return Err("over-max"); }
        if line.trim().is_empty() { continue; }
        out.push(parse_line(line)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let r = parse_line("6,10.0.0.1,40000,10.0.0.2,443,ALLOW").unwrap();
        assert_eq!(r.action, "allow");
        assert_eq!(r.dport, 443);
    }

    #[test]
    fn rejects() {
        assert_eq!(parse_line("6,1,x,2,80,allow"), Err("bad-sport"));
        assert_eq!(normalize_batch(&["6,1,1,2,80,allow"; 3], 2), Err("over-max"));
    }
}
