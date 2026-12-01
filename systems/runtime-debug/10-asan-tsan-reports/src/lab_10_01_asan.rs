//! Lab 10-01 — ASan report header parse
//! Failure modes: bad-header · empty · unknown-error

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsanHit { pub error: String, pub thread: u32, pub addr: u64 }

pub fn parse_asan_summary(line: &str) -> Result<AsanHit, &'static str> {
    // ERROR: AddressSanitizer: heap-buffer-overflow on address 0x... at pc ... thread T0
    let line = line.trim();
    if line.is_empty() { return Err("empty"); }
    if !line.contains("AddressSanitizer:") { return Err("bad-header"); }
    let error = if line.contains("heap-buffer-overflow") {
        "heap-buffer-overflow"
    } else if line.contains("stack-buffer-overflow") {
        "stack-buffer-overflow"
    } else if line.contains("use-after-free") {
        "use-after-free"
    } else if line.contains("double-free") {
        "double-free"
    } else {
        return Err("unknown-error");
    };
    let addr = line
        .split_whitespace()
        .find(|t| t.starts_with("0x"))
        .and_then(|t| u64::from_str_radix(t.trim_start_matches("0x"), 16).ok())
        .unwrap_or(0);
    let thread = if let Some(i) = line.find("thread T") {
        line[i+8..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0)
    } else { 0 };
    Ok(AsanHit { error: error.into(), thread, addr })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        let l = "ERROR: AddressSanitizer: heap-buffer-overflow on address 0xdeadbeef at pc 0x1 thread T3";
        let h = parse_asan_summary(l).unwrap();
        assert_eq!(h.error, "heap-buffer-overflow");
        assert_eq!(h.thread, 3);
        assert_eq!(h.addr, 0xdeadbeef);
        assert_eq!(parse_asan_summary("nope"), Err("bad-header"));
    }
}
