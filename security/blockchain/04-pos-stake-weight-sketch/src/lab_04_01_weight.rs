//! Lab 04-01 — stake-weighted vote tally + quorum
//!
//! **WHY:** PoS façades weight votes by bonded stake. A proposal passes only when
//! weighted yes ≥ quorum fraction of total counted stake.
//! **WORKED EXAMPLE:** stakes 100+50 yes, 40 no, quorum 2/3 of 190 → pass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StakeErr {
    EmptyVotes,
    QuorumOutOfRange,
    Overflow,
    NoCountedStake,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vote {
    pub voter_id: String,
    pub stake: u64,
    pub approve: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tally {
    pub yes_weight: u64,
    pub no_weight: u64,
    pub total_weight: u64,
    pub passed: bool,
}

/// Quorum is `quorum_num / quorum_den` of total counted stake (e.g. 2/3).
pub fn tally_weighted(
    votes: &[Vote],
    quorum_num: u64,
    quorum_den: u64,
) -> Result<Tally, StakeErr> {
    if votes.is_empty() {
        return Err(StakeErr::EmptyVotes);
    }
    if quorum_den == 0 || quorum_num == 0 || quorum_num > quorum_den {
        return Err(StakeErr::QuorumOutOfRange);
    }
    let mut yes = 0u64;
    let mut no = 0u64;
    for v in votes {
        if v.approve {
            yes = yes.checked_add(v.stake).ok_or(StakeErr::Overflow)?;
        } else {
            no = no.checked_add(v.stake).ok_or(StakeErr::Overflow)?;
        }
    }
    let total = yes.checked_add(no).ok_or(StakeErr::Overflow)?;
    if total == 0 {
        return Err(StakeErr::NoCountedStake);
    }
    // passed iff yes * den >= total * num  (avoid float)
    let lhs = yes
        .checked_mul(quorum_den)
        .ok_or(StakeErr::Overflow)?;
    let rhs = total
        .checked_mul(quorum_num)
        .ok_or(StakeErr::Overflow)?;
    Ok(Tally {
        yes_weight: yes,
        no_weight: no,
        total_weight: total,
        passed: lhs >= rhs,
    })
}

pub fn weight_of(votes: &[Vote], approve_only: bool) -> Result<u64, StakeErr> {
    let mut w = 0u64;
    for v in votes {
        if !approve_only || v.approve {
            w = w.checked_add(v.stake).ok_or(StakeErr::Overflow)?;
        }
    }
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(id: &str, stake: u64, approve: bool) -> Vote {
        Vote {
            voter_id: id.into(),
            stake,
            approve,
        }
    }

    #[test]
    fn quorum_two_thirds_passes() {
        let votes = vec![v("a", 100, true), v("b", 50, true), v("c", 40, false)];
        let t = tally_weighted(&votes, 2, 3).unwrap();
        assert_eq!(t.yes_weight, 150);
        assert_eq!(t.total_weight, 190);
        assert!(t.passed);
        assert_eq!(weight_of(&votes, true).unwrap(), 150);
    }

    #[test]
    fn fails_quorum_and_rejects_bad_params() {
        let votes = vec![v("a", 10, true), v("b", 90, false)];
        let t = tally_weighted(&votes, 2, 3).unwrap();
        assert!(!t.passed);
        assert_eq!(tally_weighted(&[], 1, 2), Err(StakeErr::EmptyVotes));
        assert_eq!(
            tally_weighted(&[v("a", 1, true)], 0, 2),
            Err(StakeErr::QuorumOutOfRange)
        );
        assert_eq!(
            tally_weighted(&[v("a", 0, true), v("b", 0, false)], 1, 2),
            Err(StakeErr::NoCountedStake)
        );
    }
}
