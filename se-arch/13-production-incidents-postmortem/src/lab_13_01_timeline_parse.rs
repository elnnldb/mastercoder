//! Lab 13-01 — Incident timeline parse
//!
//! **WHY:** Postmortems need ordered facts. Parse timestamped events into a timeline.
//! **WORKED EXAMPLE:** detect detection→mitigation→resolve durations.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub ts_unix: i64,
    pub kind: String,
    pub note: String,
}

/// Parse `ISO8601|kind|note` with basic RFC3339 (UTC Z) support.
pub fn parse_line(line: &str) -> Result<Event, &'static str> {
    let mut parts = line.splitn(3, '|');
    let ts_s = parts.next().ok_or("ts")?;
    let kind = parts.next().ok_or("kind")?;
    let note = parts.next().ok_or("note")?;
    let ts_unix = parse_rfc3339_utc(ts_s)?;
    Ok(Event {
        ts_unix,
        kind: kind.trim().to_string(),
        note: note.trim().to_string(),
    })
}

fn parse_rfc3339_utc(s: &str) -> Result<i64, &'static str> {
    // Expect YYYY-MM-DDTHH:MM:SSZ
    let s = s.trim().trim_end_matches('Z');
    let (date, time) = s.split_once('T').ok_or("fmt")?;
    let mut dp = date.split('-');
    let y: i32 = dp.next().ok_or("y")?.parse().map_err(|_| "y")?;
    let mo: u32 = dp.next().ok_or("m")?.parse().map_err(|_| "m")?;
    let d: u32 = dp.next().ok_or("d")?.parse().map_err(|_| "d")?;
    let mut tp = time.split(':');
    let h: u32 = tp.next().ok_or("h")?.parse().map_err(|_| "h")?;
    let mi: u32 = tp.next().ok_or("mi")?.parse().map_err(|_| "mi")?;
    let sec: u32 = tp.next().ok_or("s")?.parse().map_err(|_| "s")?;
    Ok(days_from_civil(y, mo, d)? * 86400 + (h as i64) * 3600 + (mi as i64) * 60 + sec as i64)
}

fn days_from_civil(y: i32, m: u32, d: u32) -> Result<i64, &'static str> {
    // Howard Hinnant algorithm
    let mut y = y as i64;
    let m = m as i64;
    let d = d as i64;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err("date");
    }
    y -= if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468)
}

pub fn duration_seconds(events: &[Event], start_kind: &str, end_kind: &str) -> Option<i64> {
    let start = events.iter().find(|e| e.kind == start_kind)?;
    let end = events.iter().find(|e| e.kind == end_kind)?;
    Some(end.ts_unix - start.ts_unix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline() {
        let lines = [
            "2024-01-01T10:00:00Z|detect|p99 spike",
            "2024-01-01T10:05:00Z|mitigate|rollback",
            "2024-01-01T10:20:00Z|resolve|stable",
        ];
        let ev: Vec<_> = lines.iter().map(|l| parse_line(l).unwrap()).collect();
        assert_eq!(duration_seconds(&ev, "detect", "mitigate"), Some(300));
        assert_eq!(duration_seconds(&ev, "detect", "resolve"), Some(1200));
    }
}
