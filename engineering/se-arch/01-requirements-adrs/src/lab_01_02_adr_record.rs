//! Lab 01-02 — ADR record
//!
//! **WHY:** Decisions without context rot. ADRs capture status, context, consequences.
//! **WORKED EXAMPLE:** Accept PostgreSQL; supersede SQLite sketch.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdrStatus {
    Proposed,
    Accepted,
    Superseded,
    Deprecated,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adr {
    pub number: u32,
    pub title: String,
    pub status: AdrStatus,
    pub context: String,
    pub decision: String,
    pub consequences: Vec<String>,
    pub supersedes: Option<u32>,
}

pub fn accept(adr: &mut Adr) {
    adr.status = AdrStatus::Accepted;
}

pub fn supersede(old: &mut Adr, new: &mut Adr) {
    old.status = AdrStatus::Superseded;
    new.supersedes = Some(old.number);
    new.status = AdrStatus::Accepted;
}

pub fn is_active(adr: &Adr) -> bool {
    adr.status == AdrStatus::Accepted
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adr(n: u32, title: &str, status: AdrStatus) -> Adr {
        Adr {
            number: n,
            title: title.into(),
            status,
            context: "c".into(),
            decision: "d".into(),
            consequences: vec![],
            supersedes: None,
        }
    }

    #[test]
    fn accept_marks_active() {
        let mut a = adr(1, "Use SQLite", AdrStatus::Proposed);
        accept(&mut a);
        assert!(is_active(&a));
    }

    #[test]
    fn supersede_chain() {
        let mut old = adr(1, "SQLite", AdrStatus::Accepted);
        let mut new = Adr {
            number: 2,
            title: "Postgres".into(),
            status: AdrStatus::Proposed,
            context: "scale".into(),
            decision: "pg".into(),
            consequences: vec!["ops cost".into()],
            supersedes: None,
        };
        supersede(&mut old, &mut new);
        assert_eq!(old.status, AdrStatus::Superseded);
        assert_eq!(new.supersedes, Some(1));
        assert!(is_active(&new));
    }
}
