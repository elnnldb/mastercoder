//! Lab 04-02 — dust stake ignore + positive stake gate
//!
//! **WHY:** Dust stakes inflate voter counts without economic weight and enable
//! cheap Sybil noise. Ignore stake below `min_stake`; require strictly positive
//! min for the filter itself.
//! **WORKED EXAMPLE:** min=10 filters stake=5; tally uses remaining weights only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DustErr {
    NonPositiveMinStake,
    EmptyAfterDustFilter,
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StakeVote {
    pub id: String,
    pub stake: u64,
    pub approve: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilteredTally {
    pub counted: Vec<StakeVote>,
    pub ignored_dust: usize,
    pub yes: u64,
    pub no: u64,
    pub passed_majority: bool,
}

pub fn require_positive_min(min_stake: u64) -> Result<(), DustErr> {
    if min_stake == 0 {
        Err(DustErr::NonPositiveMinStake)
    } else {
        Ok(())
    }
}

pub fn filter_dust(votes: &[StakeVote], min_stake: u64) -> Result<Vec<StakeVote>, DustErr> {
    require_positive_min(min_stake)?;
    Ok(votes
        .iter()
        .filter(|v| v.stake >= min_stake)
        .cloned()
        .collect())
}

pub fn tally_ignoring_dust(
    votes: &[StakeVote],
    min_stake: u64,
) -> Result<FilteredTally, DustErr> {
    let counted = filter_dust(votes, min_stake)?;
    if counted.is_empty() {
        return Err(DustErr::EmptyAfterDustFilter);
    }
    let ignored_dust = votes.len() - counted.len();
    let mut yes = 0u64;
    let mut no = 0u64;
    for v in &counted {
        if v.approve {
            yes = yes.checked_add(v.stake).ok_or(DustErr::Overflow)?;
        } else {
            no = no.checked_add(v.stake).ok_or(DustErr::Overflow)?;
        }
    }
    Ok(FilteredTally {
        counted,
        ignored_dust,
        yes,
        no,
        passed_majority: yes > no,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sv(id: &str, stake: u64, approve: bool) -> StakeVote {
        StakeVote {
            id: id.into(),
            stake,
            approve,
        }
    }

    #[test]
    fn dust_filtered_majority_passes() {
        let votes = vec![
            sv("whale", 100, true),
            sv("dust", 5, false),
            sv("mid", 20, true),
            sv("tiny", 1, false),
        ];
        let t = tally_ignoring_dust(&votes, 10).unwrap();
        assert_eq!(t.ignored_dust, 2);
        assert_eq!(t.yes, 120);
        assert_eq!(t.no, 0);
        assert!(t.passed_majority);
        assert_eq!(t.counted.len(), 2);
    }

    #[test]
    fn rejects_zero_min_and_all_dust() {
        assert_eq!(
            require_positive_min(0),
            Err(DustErr::NonPositiveMinStake)
        );
        let votes = vec![sv("a", 3, true), sv("b", 4, false)];
        assert_eq!(
            tally_ignoring_dust(&votes, 10),
            Err(DustErr::EmptyAfterDustFilter)
        );
        let kept = filter_dust(&votes, 3).unwrap();
        assert_eq!(kept.len(), 2);
    }
}
