//! Lab 05-01 — UTXO value conservation on transactions
//!
//! **WHY:** Sum(inputs) must equal sum(outputs) + fee. Inflation bugs are consensus
//! failures; conservation is checked before mutative apply.
//! **WORKED EXAMPLE:** inputs 10+5, outputs 12, fee 3 → Ok; outputs 13 → ValueMismatch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConserveErr {
    NoInputs,
    NoOutputs,
    ValueMismatch {
        inputs: u64,
        outputs: u64,
        fee: u64,
    },
    FeeExceedsInputs,
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxIn {
    pub value: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxOut {
    pub value: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConservedTx {
    pub inputs: Vec<TxIn>,
    pub outputs: Vec<TxOut>,
    pub fee: u64,
}

pub fn sum_values(mut vals: impl Iterator<Item = u64>) -> Result<u64, ConserveErr> {
    vals.try_fold(0u64, |acc, v| acc.checked_add(v).ok_or(ConserveErr::Overflow))
}

pub fn check_conservation(tx: &ConservedTx) -> Result<(u64, u64), ConserveErr> {
    if tx.inputs.is_empty() {
        return Err(ConserveErr::NoInputs);
    }
    if tx.outputs.is_empty() {
        return Err(ConserveErr::NoOutputs);
    }
    let in_sum = sum_values(tx.inputs.iter().map(|i| i.value))?;
    let out_sum = sum_values(tx.outputs.iter().map(|o| o.value))?;
    if tx.fee > in_sum {
        return Err(ConserveErr::FeeExceedsInputs);
    }
    let expected_out = in_sum
        .checked_sub(tx.fee)
        .ok_or(ConserveErr::Overflow)?;
    if out_sum != expected_out {
        return Err(ConserveErr::ValueMismatch {
            inputs: in_sum,
            outputs: out_sum,
            fee: tx.fee,
        });
    }
    Ok((in_sum, out_sum))
}

pub fn fee_from_delta(inputs: u64, outputs: u64) -> Result<u64, ConserveErr> {
    inputs
        .checked_sub(outputs)
        .ok_or(ConserveErr::ValueMismatch {
            inputs,
            outputs,
            fee: 0,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conserves_with_fee() {
        let tx = ConservedTx {
            inputs: vec![TxIn { value: 10 }, TxIn { value: 5 }],
            outputs: vec![TxOut { value: 12 }],
            fee: 3,
        };
        assert_eq!(check_conservation(&tx).unwrap(), (15, 12));
        assert_eq!(fee_from_delta(15, 12).unwrap(), 3);
    }

    #[test]
    fn rejects_mismatch_and_empty() {
        let bad = ConservedTx {
            inputs: vec![TxIn { value: 10 }],
            outputs: vec![TxOut { value: 10 }],
            fee: 1,
        };
        assert!(matches!(
            check_conservation(&bad),
            Err(ConserveErr::ValueMismatch { .. })
        ));
        assert_eq!(
            check_conservation(&ConservedTx {
                inputs: vec![],
                outputs: vec![TxOut { value: 1 }],
                fee: 0,
            }),
            Err(ConserveErr::NoInputs)
        );
        assert_eq!(
            check_conservation(&ConservedTx {
                inputs: vec![TxIn { value: 1 }],
                outputs: vec![],
                fee: 0,
            }),
            Err(ConserveErr::NoOutputs)
        );
        assert_eq!(
            check_conservation(&ConservedTx {
                inputs: vec![TxIn { value: 5 }],
                outputs: vec![TxOut { value: 1 }],
                fee: 9,
            }),
            Err(ConserveErr::FeeExceedsInputs)
        );
    }
}
