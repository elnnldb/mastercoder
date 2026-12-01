//! Lab 13-02 — Option length caps
//!
//! **WHY:** TLV length fields can claim more bytes than remain — fail closed.
//! **WORKED EXAMPLE:** Validate option length against remaining + absolute max.
//! **HARD MODE:** Wipe; rebuild remaining-budget checks.
//! DEFENSIVE — no fuzz weaponization.

pub const MAX_DHCP_OPT: usize = 255;
pub const MAX_DHCPV6_OPT: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LenCap {
    Ok,
    ExceedsAbsolute,
    ExceedsRemaining,
}

pub fn check_option_len(claimed: usize, remaining: usize, absolute_max: usize) -> LenCap {
    if claimed > absolute_max {
        return LenCap::ExceedsAbsolute;
    }
    if claimed > remaining {
        return LenCap::ExceedsRemaining;
    }
    LenCap::Ok
}

pub fn accept_option(claimed: usize, remaining: usize, absolute_max: usize) -> bool {
    check_option_len(claimed, remaining, absolute_max) == LenCap::Ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_within_budget() {
        assert!(accept_option(4, 20, MAX_DHCP_OPT));
        assert_eq!(check_option_len(4, 20, MAX_DHCP_OPT), LenCap::Ok);
    }

    #[test]
    fn exceeds_remaining() {
        assert_eq!(
            check_option_len(50, 10, MAX_DHCP_OPT),
            LenCap::ExceedsRemaining
        );
    }

    #[test]
    fn exceeds_absolute() {
        assert_eq!(
            check_option_len(2000, 5000, MAX_DHCPV6_OPT),
            LenCap::ExceedsAbsolute
        );
    }
}
