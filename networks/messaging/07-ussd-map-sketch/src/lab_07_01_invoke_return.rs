//! Lab 07-01 — Synthetic USSD MAP invoke/return
//!
//! **WHY:** USSD uses MAP-like invoke/return at a high level (lab sketch only).
//! **WORKED EXAMPLE:** Pair invoke id with return; reject unknown invoke.
//! **HARD MODE:** Wipe; rebuild. No SS7/SIGTRAN stacks or exploits.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapInvoke {
    pub invoke_id: u8,
    pub op: &'static str,
    pub ussd_string: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapReturn {
    pub invoke_id: u8,
    pub result: String,
}

pub fn match_return<'a>(inv: &MapInvoke, ret: &'a MapReturn) -> Result<&'a str, &'static str> {
    if inv.invoke_id != ret.invoke_id {
        return Err("invoke_id mismatch");
    }
    if inv.op != "processUnstructuredSS-Request" && inv.op != "unstructuredSS-Request" {
        return Err("unsupported op");
    }
    Ok(ret.result.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_invoke_return() {
        let inv = MapInvoke {
            invoke_id: 1,
            op: "processUnstructuredSS-Request",
            ussd_string: "*123#".into(),
        };
        let ret = MapReturn {
            invoke_id: 1,
            result: "OK balance".into(),
        };
        assert_eq!(match_return(&inv, &ret).unwrap(), "OK balance");
    }

    #[test]
    fn rejects_mismatch() {
        let inv = MapInvoke {
            invoke_id: 1,
            op: "processUnstructuredSS-Request",
            ussd_string: "*123#".into(),
        };
        let ret = MapReturn {
            invoke_id: 2,
            result: "x".into(),
        };
        assert!(match_return(&inv, &ret).is_err());
    }
}
