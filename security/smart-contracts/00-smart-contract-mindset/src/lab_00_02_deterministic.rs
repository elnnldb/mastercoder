//! Lab 00-02 — Deterministic EVM façade execution
//!
//! **WHY:** On-chain code must be deterministic: identical inputs → identical
//! outputs. Non-deterministic “oracles” (wall clock as randomness, unordered maps
//! as consensus state) break replay and auditability.
//! **WORKED EXAMPLE:** `exec(Call{gas:100,value:1,data_len:4})` twice yields same receipt.
//! **HARD MODE:** Wipe; rebuild DeterministicVm + reject nondeterminism markers.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub gas: u64,
    pub value: u64,
    pub data_len: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub success: bool,
    pub gas_used: u64,
    pub return_hash: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DetErr {
    ZeroGas,
    DataTooLarge { len: usize, max: usize },
    NondeterministicSource(&'static str),
}

const MAX_CALLDATA: usize = 1024;

/// Pure execution façade: gas burn + toy return hash from inputs only.
pub fn exec(call: &Call) -> Result<Receipt, DetErr> {
    if call.gas == 0 {
        return Err(DetErr::ZeroGas);
    }
    if call.data_len > MAX_CALLDATA {
        return Err(DetErr::DataTooLarge {
            len: call.data_len,
            max: MAX_CALLDATA,
        });
    }
    let base = 21u64;
    let data_cost = (call.data_len as u64).saturating_mul(16);
    let gas_used = base.saturating_add(data_cost).min(call.gas);
    let return_hash = call
        .gas
        .wrapping_mul(0x9e37)
        .wrapping_add(call.value.wrapping_mul(0x85eb))
        .wrapping_add(call.data_len as u64);
    Ok(Receipt {
        success: gas_used < call.gas || call.data_len == 0,
        gas_used,
        return_hash,
    })
}

/// Reject labels that inject nondeterminism into a “contract” study path.
pub fn reject_nondeterminism(source: &str) -> Result<(), DetErr> {
    let s = source.trim().to_ascii_lowercase();
    for bad in ["wall-clock", "random", "unordered-iter", "thread-id"] {
        if s.contains(bad) {
            return Err(DetErr::NondeterministicSource(bad));
        }
    }
    Ok(())
}

/// True when two independent execs of the same call agree bit-for-bit.
pub fn same_input_same_out(a: &Call, b: &Call) -> bool {
    match (exec(a), exec(b)) {
        (Ok(ra), Ok(rb)) => ra == rb && a == b,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_receipt() {
        let c = Call {
            gas: 100,
            value: 1,
            data_len: 4,
        };
        let r1 = exec(&c).unwrap();
        let r2 = exec(&c).unwrap();
        assert_eq!(r1, r2);
        assert!(same_input_same_out(&c, &c));
    }

    #[test]
    fn rejects_bad_inputs_and_nondet() {
        assert!(matches!(
            exec(&Call {
                gas: 0,
                value: 0,
                data_len: 0
            }),
            Err(DetErr::ZeroGas)
        ));
        assert!(matches!(
            exec(&Call {
                gas: 10,
                value: 0,
                data_len: 9999
            }),
            Err(DetErr::DataTooLarge { .. })
        ));
        assert!(matches!(
            reject_nondeterminism("use wall-clock for seed"),
            Err(DetErr::NondeterministicSource(_))
        ));
        assert!(reject_nondeterminism("block-number-input").is_ok());
    }
}
