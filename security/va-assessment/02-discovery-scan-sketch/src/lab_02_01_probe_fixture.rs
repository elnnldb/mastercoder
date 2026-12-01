//! Lab 02-01 — Probe result fixture schema
//!
//! **WHY:** Discovery uses synthetic probe results — never live attack traffic.
//! **WORKED EXAMPLE:** ProbeResult fixture with host + alive flag + latency.
//! **HARD MODE:** Wipe; rebuild ProbeResult + parse_probe_line.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeResult {
    pub host: String,
    pub alive: bool,
    pub rtt_ms: Option<u32>,
}

/// Fixture line format: `host|alive|rtt` where alive is 0/1 and rtt may be `-`.
pub fn parse_probe_line(line: &str) -> Result<ProbeResult, String> {
    let mut parts = line.split('|');
    let host = parts.next().ok_or("missing host")?.trim().to_string();
    if host.is_empty() {
        return Err("empty host".into());
    }
    let alive_s = parts.next().ok_or("missing alive")?.trim();
    let alive = match alive_s {
        "1" | "true" => true,
        "0" | "false" => false,
        _ => return Err(format!("bad alive: {alive_s}")),
    };
    let rtt_s = parts.next().unwrap_or("-").trim();
    let rtt_ms = if rtt_s == "-" || rtt_s.is_empty() {
        None
    } else {
        Some(rtt_s.parse::<u32>().map_err(|e| e.to_string())?)
    };
    Ok(ProbeResult { host, alive, rtt_ms })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_alive() {
        let p = parse_probe_line("10.0.0.5|1|12").unwrap();
        assert_eq!(
            p,
            ProbeResult {
                host: "10.0.0.5".into(),
                alive: true,
                rtt_ms: Some(12)
            }
        );
    }

    #[test]
    fn parses_dead() {
        let p = parse_probe_line("10.0.0.9|0|-").unwrap();
        assert!(!p.alive);
        assert!(p.rtt_ms.is_none());
    }
}
