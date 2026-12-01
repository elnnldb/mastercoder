//! Lab 00-01 — Health vs metrics vs logs
//!
//! **WHY:** Mixing signal types hides failures; pick the right channel.
//! **WORKED EXAMPLE:** Classify signals into Health / Metrics / Logs.
//! **HARD MODE:** Wipe; rebuild the taxonomy map.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Health,
    Metrics,
    Logs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    LivenessProbeResult,
    RequestLatencyHistogram,
    ErrorStackTrace,
    ReadinessJsonStatus,
    RequestCounter,
    AuditLoginEvent,
}

pub fn channel_for(signal: Signal) -> Channel {
    match signal {
        Signal::LivenessProbeResult | Signal::ReadinessJsonStatus => Channel::Health,
        Signal::RequestLatencyHistogram | Signal::RequestCounter => Channel::Metrics,
        Signal::ErrorStackTrace | Signal::AuditLoginEvent => Channel::Logs,
    }
}

pub fn health_is_not_metrics() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probes_are_health() {
        assert_eq!(channel_for(Signal::LivenessProbeResult), Channel::Health);
        assert_eq!(channel_for(Signal::ReadinessJsonStatus), Channel::Health);
    }

    #[test]
    fn counters_histograms_are_metrics() {
        assert_eq!(channel_for(Signal::RequestCounter), Channel::Metrics);
        assert_eq!(channel_for(Signal::RequestLatencyHistogram), Channel::Metrics);
    }

    #[test]
    fn events_are_logs() {
        assert_eq!(channel_for(Signal::ErrorStackTrace), Channel::Logs);
        assert_eq!(channel_for(Signal::AuditLoginEvent), Channel::Logs);
        assert!(health_is_not_metrics());
    }
}
