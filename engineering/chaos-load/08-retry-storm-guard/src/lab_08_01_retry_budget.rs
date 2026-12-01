//! Lab 08-01 — Retry storm budget
//! Failure modes: zero-budget · projected-over · empty-client

pub fn projected_retries(clients: u32, retries_per: u32) -> Result<u64, &'static str> {
    if clients == 0 { return Err("empty-client"); }
    Ok(clients as u64 * retries_per as u64)
}

pub fn allow_retry_storm(clients: u32, retries_per: u32, cap: u64) -> Result<(), &'static str> {
    if cap == 0 { return Err("zero-budget"); }
    let p = projected_retries(clients, retries_per)?;
    if p > cap { return Err("projected-over"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storm_trip() {
        assert!(allow_retry_storm(100, 3, 500).is_ok());
        assert_eq!(allow_retry_storm(100, 10, 500), Err("projected-over"));
        assert_eq!(allow_retry_storm(0, 1, 10), Err("empty-client"));
    }
}
