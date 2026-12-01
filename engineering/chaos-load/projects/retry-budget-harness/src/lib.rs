//! Adversarial retry-storm budget gate.

pub fn projected(clients: u32, retries: u32) -> Result<u64, &'static str> {
    if clients == 0 {
        return Err("no-clients");
    }
    Ok(u64::from(clients) * u64::from(retries))
}

pub fn admit(clients: u32, retries: u32, cap: u64) -> Result<(), &'static str> {
    if cap == 0 {
        return Err("zero-cap");
    }
    let p = projected(clients, retries)?;
    if p > cap {
        return Err("storm");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_cap() {
        assert!(admit(50, 2, 200).is_ok());
    }

    #[test]
    fn storm_and_zero() {
        assert_eq!(admit(100, 5, 200), Err("storm"));
        assert_eq!(admit(10, 1, 0), Err("zero-cap"));
        assert_eq!(admit(0, 1, 10), Err("no-clients"));
    }
}
