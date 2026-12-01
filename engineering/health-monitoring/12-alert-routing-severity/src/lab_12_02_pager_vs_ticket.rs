//! Lab 12-02 — Pager vs ticket route
//!
//! **WHY:** Wrong channel burns trust (pages for tickets, silence for pages).
//! **WORKED EXAMPLE:** Map severity → RouteChannel.
//! **HARD MODE:** Wipe; rebuild route_for.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteChannel {
    LogDigest,
    Ticket,
    Pager,
}

pub fn route_for(sev: Severity) -> RouteChannel {
    match sev {
        Severity::Critical => RouteChannel::Pager,
        Severity::Warning => RouteChannel::Ticket,
        Severity::Info => RouteChannel::LogDigest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_pages() {
        assert_eq!(route_for(Severity::Critical), RouteChannel::Pager);
    }

    #[test]
    fn warning_tickets() {
        assert_eq!(route_for(Severity::Warning), RouteChannel::Ticket);
    }

    #[test]
    fn info_logs() {
        assert_eq!(route_for(Severity::Info), RouteChannel::LogDigest);
    }
}
