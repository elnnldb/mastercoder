//! Lab 05-01 — Requests & limits
//!
//! **WHY:** requests ≤ limits for cpu/memory; requests drive scheduling.
//! **WORKED EXAMPLE:** Validate resource quantities and inequalities.
//! **HARD MODE:** Wipe; rebuild resource validate.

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
pub enum ResError {
    RequestAboveLimitCpu,
    RequestAboveLimitMem,
}

pub fn validate_resources(r: &Resources) -> Result<(), ResError> {
    if let (Some(req), Some(lim)) = (r.requests.cpu_millicores, r.limits.cpu_millicores) {
        if req > lim {
            return Err(ResError::RequestAboveLimitCpu);
        }
    }
    if let (Some(req), Some(lim)) = (r.requests.memory_bytes, r.limits.memory_bytes) {
        if req > lim {
            return Err(ResError::RequestAboveLimitMem);
        }
    }
    Ok(())
}

pub fn effective_cpu_request(r: &Resources) -> u32 {
    r.requests.cpu_millicores.unwrap_or(0)
}

pub fn effective_mem_request(r: &Resources) -> u64 {
    r.requests.memory_bytes.unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_request_le_limit() {
        let r = Resources {
            requests: ResourceQty { cpu_millicores: Some(100), memory_bytes: Some(64) },
            limits: ResourceQty { cpu_millicores: Some(200), memory_bytes: Some(128) },
        };
        assert!(validate_resources(&r).is_ok());
        assert_eq!(effective_cpu_request(&r), 100);
    }

    #[test]
    fn rejects_request_above_limit() {
        let r = Resources {
            requests: ResourceQty { cpu_millicores: Some(300), memory_bytes: None },
            limits: ResourceQty { cpu_millicores: Some(200), memory_bytes: None },
        };
        assert_eq!(validate_resources(&r), Err(ResError::RequestAboveLimitCpu));
    }

    #[test]
    fn allows_request_without_limit() {
        let r = Resources {
            requests: ResourceQty { cpu_millicores: Some(100), memory_bytes: Some(10) },
            limits: ResourceQty::default(),
        };
        assert!(validate_resources(&r).is_ok());
    }
}
