//! Lab 05-01 — Parse /proc/pid/maps-like lines
//! Failure modes: bad-range · empty · perms

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapRegion {
    pub start: u64,
    pub end: u64,
    pub perms: String,
    pub path: String,
}

pub fn parse_map_line(line: &str) -> Result<MapRegion, &'static str> {
    // start-end perms offset dev inode path
    let line = line.trim();
    if line.is_empty() { return Err("empty"); }
    let mut parts = line.split_whitespace();
    let range = parts.next().ok_or("bad-range")?;
    let perms = parts.next().ok_or("perms")?.to_string();
    if perms.len() < 3 { return Err("perms"); }
    let _offset = parts.next();
    let _dev = parts.next();
    let _inode = parts.next();
    let path = parts.collect::<Vec<_>>().join(" ");
    let (a, b) = range.split_once('-').ok_or("bad-range")?;
    let start = u64::from_str_radix(a, 16).map_err(|_| "bad-range")?;
    let end = u64::from_str_radix(b, 16).map_err(|_| "bad-range")?;
    if end <= start { return Err("bad-range"); }
    Ok(MapRegion { start, end, perms, path })
}

pub fn lookup(maps: &[MapRegion], addr: u64) -> Result<&MapRegion, &'static str> {
    maps.iter().find(|m| addr >= m.start && addr < m.end).ok_or("unmapped")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_lookup() {
        let m = parse_map_line("00400000-00410000 r-xp 00000000 00:00 0 /bin/app").unwrap();
        assert_eq!(m.start, 0x400000);
        assert_eq!(lookup(&[m.clone()], 0x400100).unwrap().path, "/bin/app");
        assert_eq!(lookup(&[m], 0x500000), Err("unmapped"));
    }
}
