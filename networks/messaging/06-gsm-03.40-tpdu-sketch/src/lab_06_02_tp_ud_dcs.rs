//! Lab 06-02 — TP-UD length vs DCS sketch
//!
//! **WHY:** DCS selects alphabet; UD length meaning depends on coding.
//! **WORKED EXAMPLE:** Classify DCS + check UD length budget.
//! **HARD MODE:** Wipe; rebuild checks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alphabet {
    Gsm7,
    Ucs2,
    Binary,
}

pub fn alphabet_from_dcs(dcs: u8) -> Alphabet {
    match dcs & 0x0C {
        0x00 => Alphabet::Gsm7,
        0x08 => Alphabet::Ucs2,
        0x04 => Alphabet::Binary,
        _ => Alphabet::Binary,
    }
}

pub fn ud_fits(alphabet: Alphabet, ud_octets: usize) -> bool {
    match alphabet {
        Alphabet::Gsm7 => ud_octets <= 140,
        Alphabet::Ucs2 => ud_octets <= 140 && ud_octets % 2 == 0,
        Alphabet::Binary => ud_octets <= 140,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dcs_maps_alphabet() {
        assert_eq!(alphabet_from_dcs(0x00), Alphabet::Gsm7);
        assert_eq!(alphabet_from_dcs(0x08), Alphabet::Ucs2);
        assert_eq!(alphabet_from_dcs(0x04), Alphabet::Binary);
    }

    #[test]
    fn ucs2_requires_even() {
        assert!(ud_fits(Alphabet::Ucs2, 10));
        assert!(!ud_fits(Alphabet::Ucs2, 11));
        assert!(!ud_fits(Alphabet::Gsm7, 141));
    }
}
