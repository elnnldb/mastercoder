//! Lab 18-01 — Raft RequestVote grant rules
//!
//! **WHY:** Split votes and split-brain start with wrong vote grants.
//! **WORKED EXAMPLE:** Higher term + longer log → grant; stale term → deny.
//! **HARD MODE:** Wipe; track votedFor persistence across restart.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogTip {
    pub term: u64,
    pub index: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct VoteReq {
    pub term: u64,
    pub candidate_id: u64,
    pub last_log: LogTip,
}

#[derive(Debug, Clone)]
pub struct Voter {
    pub current_term: u64,
    pub voted_for: Option<u64>,
    pub log_tip: LogTip,
}

fn log_up_to_date(cand: LogTip, voter: LogTip) -> bool {
    cand.term > voter.term || (cand.term == voter.term && cand.index >= voter.index)
}

pub fn grant_vote(v: &Voter, req: VoteReq) -> bool {
    if req.term < v.current_term {
        return false;
    }
    let can_vote = match v.voted_for {
        None => true,
        Some(id) => id == req.candidate_id,
    };
    can_vote && log_up_to_date(req.last_log, v.log_tip)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voter() -> Voter {
        Voter { current_term: 2, voted_for: None, log_tip: LogTip { term: 2, index: 5 } }
    }

    #[test]
    fn grant_fresh_candidate() {
        let req = VoteReq { term: 3, candidate_id: 9, last_log: LogTip { term: 2, index: 5 } };
        assert!(grant_vote(&voter(), req));
    }

    #[test]
    fn deny_stale_term() {
        let req = VoteReq { term: 1, candidate_id: 9, last_log: LogTip { term: 2, index: 9 } };
        assert!(!grant_vote(&voter(), req));
    }

    #[test]
    fn deny_shorter_log_same_term() {
        let req = VoteReq { term: 2, candidate_id: 9, last_log: LogTip { term: 2, index: 4 } };
        assert!(!grant_vote(&voter(), req));
    }
}
