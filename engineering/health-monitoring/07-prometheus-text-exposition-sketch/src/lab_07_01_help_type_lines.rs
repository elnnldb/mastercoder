//! Lab 07-01 — HELP/TYPE lines
//!
//! **WHY:** Scrapers need HELP and TYPE before samples.
//! **WORKED EXAMPLE:** Format `# HELP` / `# TYPE` lines.
//! **HARD MODE:** Wipe; rebuild header encoder.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
}

pub fn type_token(t: MetricType) -> &'static str {
    match t {
        MetricType::Counter => "counter",
        MetricType::Gauge => "gauge",
        MetricType::Histogram => "histogram",
    }
}

pub fn help_line(name: &str, help: &str) -> String {
    format!("# HELP {name} {help}")
}

pub fn type_line(name: &str, t: MetricType) -> String {
    format!("# TYPE {name} {}", type_token(t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_headers() {
        assert_eq!(
            help_line("http_requests_total", "Total HTTP requests."),
            "# HELP http_requests_total Total HTTP requests."
        );
        assert_eq!(
            type_line("http_requests_total", MetricType::Counter),
            "# TYPE http_requests_total counter"
        );
    }
}
