//! Lab 06-01 — IR metric types
//!
//! **WHY:** Wrong type breaks PromQL and alerts (counter vs gauge).
//! **WORKED EXAMPLE:** MetricType IR + validate_counter_delta.
//! **HARD MODE:** Wipe; rebuild type enum + rules.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
}

pub fn validate_counter_delta(prev: f64, next: f64) -> Result<(), &'static str> {
    if next < prev {
        Err("counter must not decrease")
    } else {
        Ok(())
    }
}

pub fn type_name(t: MetricType) -> &'static str {
    match t {
        MetricType::Counter => "counter",
        MetricType::Gauge => "gauge",
        MetricType::Histogram => "histogram",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_rejects_decrease() {
        assert!(validate_counter_delta(10.0, 9.0).is_err());
        assert!(validate_counter_delta(10.0, 10.0).is_ok());
        assert!(validate_counter_delta(10.0, 11.0).is_ok());
    }

    #[test]
    fn type_names() {
        assert_eq!(type_name(MetricType::Counter), "counter");
        assert_eq!(type_name(MetricType::Gauge), "gauge");
        assert_eq!(type_name(MetricType::Histogram), "histogram");
    }
}
