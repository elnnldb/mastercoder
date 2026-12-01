//! Lab 00-02 — Golden signals
//!
//! **WHY:** Latency, traffic, errors, saturation cover most user-facing pain.
//! **WORKED EXAMPLE:** Map observations to golden signal kinds.
//! **HARD MODE:** Wipe; rebuild classify_golden.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoldenSignal {
    Latency,
    Traffic,
    Errors,
    Saturation,
}

pub fn classify_golden(name: &str) -> Option<GoldenSignal> {
    let n = name.to_ascii_lowercase();
    if n.contains("latency") || n.contains("duration") || n.contains("p99") {
        Some(GoldenSignal::Latency)
    } else if n.contains("qps") || n.contains("rps") || n.contains("requests_total") {
        Some(GoldenSignal::Traffic)
    } else if n.contains("error") || n.contains("5xx") || n.contains("fail") {
        Some(GoldenSignal::Errors)
    } else if n.contains("cpu") || n.contains("mem") || n.contains("queue_depth") || n.contains("saturat") {
        Some(GoldenSignal::Saturation)
    } else {
        None
    }
}

pub fn all_four_required() -> [&'static str; 4] {
    ["latency", "traffic", "errors", "saturation"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_common_names() {
        assert_eq!(classify_golden("http_request_duration_p99"), Some(GoldenSignal::Latency));
        assert_eq!(classify_golden("http_requests_total"), Some(GoldenSignal::Traffic));
        assert_eq!(classify_golden("http_5xx_errors"), Some(GoldenSignal::Errors));
        assert_eq!(classify_golden("worker_queue_depth"), Some(GoldenSignal::Saturation));
    }

    #[test]
    fn unknown_returns_none() {
        assert_eq!(classify_golden("build_info"), None);
    }

    #[test]
    fn four_signals() {
        assert_eq!(all_four_required().len(), 4);
    }
}
