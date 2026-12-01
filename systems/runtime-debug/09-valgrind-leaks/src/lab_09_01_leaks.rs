//! Lab 09-01 — Valgrind leak record classification
//! Failure modes: unknown-loss · empty-frames · zero-bytes

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loss { DefinitelyLost, IndirectlyLost, PossiblyLost, StillReachable }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leak { pub loss: Loss, pub bytes: u64, pub blocks: u32, pub frames: Vec<String> }

pub fn parse_loss(s: &str) -> Result<Loss, &'static str> {
    match s {
        "definitely lost" => Ok(Loss::DefinitelyLost),
        "indirectly lost" => Ok(Loss::IndirectlyLost),
        "possibly lost" => Ok(Loss::PossiblyLost),
        "still reachable" => Ok(Loss::StillReachable),
        _ => Err("unknown-loss"),
    }
}

pub fn record(loss: &str, bytes: u64, blocks: u32, frames: &[&str]) -> Result<Leak, &'static str> {
    if bytes == 0 || blocks == 0 { return Err("zero-bytes"); }
    if frames.is_empty() { return Err("empty-frames"); }
    Ok(Leak {
        loss: parse_loss(loss)?,
        bytes,
        blocks,
        frames: frames.iter().map(|s| (*s).into()).collect(),
    })
}

pub fn fail_on_definite(leaks: &[Leak]) -> Result<(), &'static str> {
    if leaks.iter().any(|l| l.loss == Loss::DefinitelyLost) { Err("definite-leak") } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leaks() {
        let l = record("definitely lost", 32, 1, &["malloc", "main"]).unwrap();
        assert_eq!(fail_on_definite(&[l]), Err("definite-leak"));
        assert_eq!(record("definitely lost", 0, 1, &["a"]), Err("zero-bytes"));
    }
}
