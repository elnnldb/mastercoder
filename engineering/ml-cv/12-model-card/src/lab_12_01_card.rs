//! Lab 12-01 — Model card required-field allowlist
//!
//! **WHY:** Release docs must include a fixed allowlist of fields; missing → err.
//! **WORKED EXAMPLE:** name/metrics/data_summary/intended_use present → ok.
//! **HARD MODE:** Wipe; rebuild validate_card against REQUIRED_FIELDS.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardField {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCard {
    pub fields: Vec<CardField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardErr {
    Missing(&'static str),
    EmptyValue(&'static str),
    UnknownField(String),
}

pub const REQUIRED_FIELDS: &[&str] = &[
    "name",
    "metrics",
    "data_summary",
    "intended_use",
];

pub const ALLOWED_FIELDS: &[&str] = &[
    "name",
    "metrics",
    "data_summary",
    "intended_use",
    "limitations",
    "ethical_considerations",
    "version",
];

fn lookup<'a>(card: &'a ModelCard, key: &str) -> Option<&'a str> {
    card.fields
        .iter()
        .find(|f| f.key == key)
        .map(|f| f.value.as_str())
}

pub fn validate_card(card: &ModelCard) -> Result<(), CardErr> {
    for f in &card.fields {
        if !ALLOWED_FIELDS.contains(&f.key.as_str()) {
            return Err(CardErr::UnknownField(f.key.clone()));
        }
    }
    for &req in REQUIRED_FIELDS {
        match lookup(card, req) {
            None => return Err(CardErr::Missing(req)),
            Some(v) if v.trim().is_empty() => return Err(CardErr::EmptyValue(req)),
            Some(_) => {}
        }
    }
    Ok(())
}

/// Legacy struct kept for older call sites.
pub struct Card<'a> {
    pub name: &'a str,
    pub metrics: &'a str,
    pub data_summary: &'a str,
}

pub fn complete(c: &Card) -> bool {
    let card = ModelCard {
        fields: vec![
            CardField {
                key: "name".into(),
                value: c.name.into(),
            },
            CardField {
                key: "metrics".into(),
                value: c.metrics.into(),
            },
            CardField {
                key: "data_summary".into(),
                value: c.data_summary.into(),
            },
            CardField {
                key: "intended_use".into(),
                value: "offline-eval".into(),
            },
        ],
    };
    validate_card(&card).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full_card() -> ModelCard {
        ModelCard {
            fields: vec![
                CardField {
                    key: "name".into(),
                    value: "det-v1".into(),
                },
                CardField {
                    key: "metrics".into(),
                    value: "f1=0.91".into(),
                },
                CardField {
                    key: "data_summary".into(),
                    value: "synth n=10k".into(),
                },
                CardField {
                    key: "intended_use".into(),
                    value: "lab-only".into(),
                },
            ],
        }
    }

    #[test]
    fn accepts_complete_card() {
        assert!(validate_card(&full_card()).is_ok());
        assert!(complete(&Card {
            name: "m",
            metrics: "f1",
            data_summary: "n=10"
        }));
    }

    #[test]
    fn missing_and_unknown() {
        let mut c = full_card();
        c.fields.retain(|f| f.key != "metrics");
        assert_eq!(validate_card(&c), Err(CardErr::Missing("metrics")));
        let mut c = full_card();
        c.fields.push(CardField {
            key: "ssn_sample".into(),
            value: "no".into(),
        });
        assert!(matches!(validate_card(&c), Err(CardErr::UnknownField(_))));
    }

    #[test]
    fn empty_value_rejected() {
        let mut c = full_card();
        for f in &mut c.fields {
            if f.key == "name" {
                f.value = "  ".into();
            }
        }
        assert_eq!(validate_card(&c), Err(CardErr::EmptyValue("name")));
    }
}
