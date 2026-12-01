//! Lab 10-01 — CPU utilization replicas
//!
//! **WHY:** HPA scales from current util vs target util.
//! **WORKED EXAMPLE:** desired = ceil(current_replicas * current_util / target_util).
//! **HARD MODE:** Wipe; rebuild desired_replicas.

pub fn desired_replicas(
    current_replicas: u32,
    current_util_percent: u32,
    target_util_percent: u32,
) -> Result<u32, &'static str> {
    if current_replicas == 0 {
        return Err("current_replicas must be > 0");
    }
    if target_util_percent == 0 {
        return Err("target_util_percent must be > 0");
    }
    // Integer ceil: (a*b + t - 1) / t
    let num = u64::from(current_replicas) * u64::from(current_util_percent);
    let den = u64::from(target_util_percent);
    let desired = ((num + den - 1) / den) as u32;
    Ok(desired.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_up_when_hot() {
        // 2 replicas at 80% with target 50% ⇒ ceil(2*80/50)=ceil(3.2)=4
        assert_eq!(desired_replicas(2, 80, 50).unwrap(), 4);
    }

    #[test]
    fn scales_down_when_cool() {
        // 4 replicas at 20% target 50% ⇒ ceil(4*20/50)=ceil(1.6)=2
        assert_eq!(desired_replicas(4, 20, 50).unwrap(), 2);
    }

    #[test]
    fn rejects_zero() {
        assert!(desired_replicas(0, 50, 50).is_err());
        assert!(desired_replicas(1, 50, 0).is_err());
    }
}
