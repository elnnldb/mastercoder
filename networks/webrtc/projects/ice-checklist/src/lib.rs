//! ICE checklist: gather → check → nominate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairState { Waiting, InProgress, Succeeded, Failed }

#[derive(Debug, Clone)]
pub struct Pair { pub id: u32, pub local: String, pub remote: String, pub state: PairState, pub priority: u32 }

#[derive(Debug, Default)]
pub struct Checklist { pub pairs: Vec<Pair>, pub nominated: Option<u32> }

impl Checklist {
    pub fn add(&mut self, id: u32, local: &str, remote: &str, priority: u32) -> Result<(), &'static str> {
        if local.is_empty() || remote.is_empty() { return Err("empty-cand"); }
        self.pairs.push(Pair { id, local: local.into(), remote: remote.into(), state: PairState::Waiting, priority });
        Ok(())
    }
    pub fn check(&mut self, id: u32, ok: bool) -> Result<(), &'static str> {
        let p = self.pairs.iter_mut().find(|p| p.id == id).ok_or("unknown")?;
        p.state = if ok { PairState::Succeeded } else { PairState::Failed };
        Ok(())
    }
    pub fn nominate_best(&mut self) -> Result<u32, &'static str> {
        let best = self.pairs.iter().filter(|p| p.state == PairState::Succeeded).max_by_key(|p| p.priority).ok_or("none-succeeded")?;
        self.nominated = Some(best.id);
        Ok(best.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nominate() {
        let mut c = Checklist::default();
        c.add(1, "1.1.1.1", "2.2.2.2", 10).unwrap();
        c.add(2, "3.3.3.3", "4.4.4.4", 20).unwrap();
        c.check(1, true).unwrap();
        c.check(2, true).unwrap();
        assert_eq!(c.nominate_best().unwrap(), 2);
    }
}
