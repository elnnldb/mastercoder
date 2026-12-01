//! Lab 03-02 — reject insufficient PoW / require positive difficulty
//!
//! **WHY:** A miner claim with difficulty 0 or a digest that fails the leading-zero
//! gate must never enter the tip set. Positive work is a hard precondition.
//! **WORKED EXAMPLE:** need=3, digest=`000a..` → Ok; need=0 or `00ba..` → Err.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkErr {
    NonPositiveDifficulty,
    EmptyDigest,
    InsufficientWork { need: u32, have: u32 },
    NonceExhausted { attempts: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkClaim {
    pub digest_hex: String,
    pub difficulty: u32,
    pub nonce: u64,
}

fn leading_zeros(hex: &str) -> Result<u32, WorkErr> {
    if hex.is_empty() {
        return Err(WorkErr::EmptyDigest);
    }
    let mut n = 0u32;
    for c in hex.chars() {
        if c == '0' {
            n += 1;
        } else if c.is_ascii_hexdigit() {
            break;
        } else {
            return Err(WorkErr::EmptyDigest);
        }
    }
    Ok(n)
}

pub fn require_positive_difficulty(d: u32) -> Result<(), WorkErr> {
    if d == 0 {
        Err(WorkErr::NonPositiveDifficulty)
    } else {
        Ok(())
    }
}

pub fn validate_work_claim(claim: &WorkClaim) -> Result<(), WorkErr> {
    require_positive_difficulty(claim.difficulty)?;
    let have = leading_zeros(&claim.digest_hex)?;
    if have >= claim.difficulty {
        Ok(())
    } else {
        Err(WorkErr::InsufficientWork {
            need: claim.difficulty,
            have,
        })
    }
}

/// Brute-force search for a nonce yielding `need` leading zero nibbles on
/// `prefix|nonce` FNV digest. Lab toy only — capped attempts.
pub fn mine_toy(prefix: &str, need: u32, max_attempts: u32) -> Result<(u64, String), WorkErr> {
    require_positive_difficulty(need)?;
    let mut hash: u64;
    for nonce in 0..u64::from(max_attempts) {
        let mut data = prefix.as_bytes().to_vec();
        data.extend_from_slice(&nonce.to_le_bytes());
        hash = 0xcbf29ce484222325;
        for &b in &data {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        let digest = format!("{:016x}", hash);
        if leading_zeros(&digest)? >= need {
            return Ok((nonce, digest));
        }
    }
    Err(WorkErr::NonceExhausted {
        attempts: max_attempts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_difficulty_and_valid_claim() {
        require_positive_difficulty(3).unwrap();
        validate_work_claim(&WorkClaim {
            digest_hex: "000abcde".into(),
            difficulty: 3,
            nonce: 1,
        })
        .unwrap();
        let (nonce, dig) = mine_toy("block", 1, 50_000).unwrap();
        assert!(leading_zeros(&dig).unwrap() >= 1);
        assert!(nonce < 50_000);
    }

    #[test]
    fn rejects_zero_diff_and_weak_work() {
        assert_eq!(
            require_positive_difficulty(0),
            Err(WorkErr::NonPositiveDifficulty)
        );
        assert!(matches!(
            validate_work_claim(&WorkClaim {
                digest_hex: "00ba".into(),
                difficulty: 3,
                nonce: 0,
            }),
            Err(WorkErr::InsufficientWork { need: 3, have: 2 })
        ));
        assert_eq!(
            validate_work_claim(&WorkClaim {
                digest_hex: String::new(),
                difficulty: 1,
                nonce: 0,
            }),
            Err(WorkErr::EmptyDigest)
        );
        assert!(matches!(
            mine_toy("x", 8, 10),
            Err(WorkErr::NonceExhausted { .. })
        ));
    }
}
