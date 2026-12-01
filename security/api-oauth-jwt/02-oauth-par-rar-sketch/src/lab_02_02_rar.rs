//! Lab 02-02 — Rich Authorization Request field catalog (fail-closed)
//! Failure modes: missing-type · unknown-detail-field · empty-actions · empty-details · unknown-type

use std::collections::BTreeMap;

pub const RAR_DETAIL_ALLOWED: &[&str] = &[
    "type",
    "locations",
    "actions",
    "datatypes",
    "identifier",
    "privileges",
];

pub const RAR_TYPES: &[&str] = &[
    "payment_initiation",
    "account_information",
    "file_access",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthDetail {
    pub fields: BTreeMap<String, String>,
}

/// Parse one authorization_details object from key/value pairs.
pub fn parse_auth_detail(pairs: &[(&str, &str)]) -> Result<AuthDetail, &'static str> {
    if pairs.is_empty() {
        return Err("empty-detail");
    }
    let mut fields = BTreeMap::new();
    for (k, v) in pairs {
        if !RAR_DETAIL_ALLOWED.contains(k) {
            return Err("unknown-detail-field");
        }
        if v.trim().is_empty() {
            return Err("empty-value");
        }
        fields.insert((*k).to_string(), (*v).to_string());
    }
    let typ = fields.get("type").ok_or("missing-type")?;
    if !RAR_TYPES.contains(&typ.as_str()) {
        return Err("unknown-type");
    }
    if let Some(actions) = fields.get("actions") {
        if actions.split(',').any(|a| a.trim().is_empty()) {
            return Err("empty-actions");
        }
    }
    Ok(AuthDetail { fields })
}

pub fn parse_rar_batch(details: &[&[(&str, &str)]]) -> Result<Vec<AuthDetail>, &'static str> {
    if details.is_empty() {
        return Err("empty-details");
    }
    let mut out = Vec::with_capacity(details.len());
    for d in details {
        out.push(parse_auth_detail(d)?);
    }
    Ok(out)
}

pub fn action_allowed(detail: &AuthDetail, action: &str) -> Result<(), &'static str> {
    if action.is_empty() {
        return Err("empty-action");
    }
    let Some(actions) = detail.fields.get("actions") else {
        return Err("no-actions");
    };
    if actions.split(',').map(str::trim).any(|a| a == action) {
        Ok(())
    } else {
        Err("action-denied")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_known_rar() {
        let d = parse_auth_detail(&[
            ("type", "payment_initiation"),
            ("actions", "initiate,status"),
            ("locations", "https://api.bank/payments"),
        ])
        .unwrap();
        assert!(action_allowed(&d, "initiate").is_ok());
        assert_eq!(action_allowed(&d, "delete"), Err("action-denied"));
    }

    #[test]
    fn rejects_unknown_and_missing() {
        assert_eq!(
            parse_auth_detail(&[("type", "evil_type"), ("actions", "x")]),
            Err("unknown-type")
        );
        assert_eq!(
            parse_auth_detail(&[("actions", "x")]),
            Err("missing-type")
        );
        assert_eq!(
            parse_auth_detail(&[("type", "file_access"), ("extra", "1")]),
            Err("unknown-detail-field")
        );
    }

    #[test]
    fn batch_and_empty() {
        assert_eq!(parse_rar_batch(&[]), Err("empty-details"));
        let batch = parse_rar_batch(&[&[
            ("type", "account_information"),
            ("actions", "list"),
        ]])
        .unwrap();
        assert_eq!(batch.len(), 1);
        assert_eq!(action_allowed(&batch[0], ""), Err("empty-action"));
    }
}
