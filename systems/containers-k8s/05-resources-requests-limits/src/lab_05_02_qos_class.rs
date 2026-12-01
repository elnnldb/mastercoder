//! Lab 05-02 — QoS class
//!
//! **WHY:** Guaranteed / Burstable / BestEffort drive eviction priority.
//! **WORKED EXAMPLE:** Classify QoS from requests/limits presence & equality.
//! **HARD MODE:** Wipe; rebuild qos_class.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceQty {
    pub cpu_millicores: Option<u32>,
    pub memory_bytes: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resources {
    pub requests: ResourceQty,
    pub limits: ResourceQty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QosClass {
    Guaranteed,
    Burstable,
    BestEffort,
}

fn any_set(q: &ResourceQty) -> bool {
    q.cpu_millicores.is_some() || q.memory_bytes.is_some()
}

fn equal_all(r: &Resources) -> bool {
    // Guaranteed: cpu & memory both set on req and lim, and equal.
    match (
        r.requests.cpu_millicores,
        r.limits.cpu_millicores,
        r.requests.memory_bytes,
        r.limits.memory_bytes,
    ) {
        (Some(rc), Some(lc), Some(rm), Some(lm)) => rc == lc && rm == lm,
        _ => false,
    }
}

pub fn qos_class(r: &Resources) -> QosClass {
    if equal_all(r) {
        return QosClass::Guaranteed;
    }
    if any_set(&r.requests) || any_set(&r.limits) {
        return QosClass::Burstable;
    }
    QosClass::BestEffort
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guaranteed_when_equal() {
        let r = Resources {
            requests: ResourceQty { cpu_millicores: Some(100), memory_bytes: Some(64) },
            limits: ResourceQty { cpu_millicores: Some(100), memory_bytes: Some(64) },
        };
        assert_eq!(qos_class(&r), QosClass::Guaranteed);
    }

    #[test]
    fn burstable_when_partial() {
        let r = Resources {
            requests: ResourceQty { cpu_millicores: Some(100), memory_bytes: None },
            limits: ResourceQty { cpu_millicores: Some(200), memory_bytes: None },
        };
        assert_eq!(qos_class(&r), QosClass::Burstable);
    }

    #[test]
    fn best_effort_when_empty() {
        let r = Resources {
            requests: ResourceQty::default(),
            limits: ResourceQty::default(),
        };
        assert_eq!(qos_class(&r), QosClass::BestEffort);
    }
}
