//! Lab 12-02 — Ethics / licensing claims on model cards
//!
//! **WHY:** Cards must attest licensed/synthetic data and forbid prod-PII claims.
//! **WORKED EXAMPLE:** licensed=true, has_prod_pii=false → ok; otherwise deny.
//! **HARD MODE:** Wipe; rebuild ethics_gate.

use crate::lab_12_01_card::{validate_card, CardErr, CardField, ModelCard};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthicsClaim {
    pub licensed: bool,
    pub has_prod_pii: bool,
    pub human_review: bool,
    pub dual_use_noted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EthicsErr {
    ProdPii,
    Unlicensed,
    MissingHumanReview,
    Card(CardErr),
}

pub fn data_claim_ok(licensed: bool) -> bool {
    licensed
}

pub fn ethics_gate(claim: &EthicsClaim) -> Result<(), EthicsErr> {
    if claim.has_prod_pii {
        return Err(EthicsErr::ProdPii);
    }
    if !claim.licensed {
        return Err(EthicsErr::Unlicensed);
    }
    if !claim.human_review {
        return Err(EthicsErr::MissingHumanReview);
    }
    Ok(())
}

pub fn card_with_ethics(card: &ModelCard, claim: &EthicsClaim) -> Result<(), EthicsErr> {
    validate_card(card).map_err(EthicsErr::Card)?;
    ethics_gate(claim)?;
    // Ensure ethical_considerations present when dual_use_noted
    if claim.dual_use_noted {
        let has = card
            .fields
            .iter()
            .any(|f| f.key == "ethical_considerations" && !f.value.trim().is_empty());
        if !has {
            return Err(EthicsErr::Card(CardErr::Missing("ethical_considerations")));
        }
    }
    Ok(())
}

pub fn attach_ethics_field(card: &mut ModelCard, text: &str) {
    if let Some(f) = card
        .fields
        .iter_mut()
        .find(|f| f.key == "ethical_considerations")
    {
        f.value = text.into();
    } else {
        card.fields.push(CardField {
            key: "ethical_considerations".into(),
            value: text.into(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_12_01_card::CardField;

    fn base_card() -> ModelCard {
        ModelCard {
            fields: vec![
                CardField {
                    key: "name".into(),
                    value: "m".into(),
                },
                CardField {
                    key: "metrics".into(),
                    value: "f1".into(),
                },
                CardField {
                    key: "data_summary".into(),
                    value: "synth".into(),
                },
                CardField {
                    key: "intended_use".into(),
                    value: "lab".into(),
                },
            ],
        }
    }

    #[test]
    fn ethics_pass() {
        let claim = EthicsClaim {
            licensed: true,
            has_prod_pii: false,
            human_review: true,
            dual_use_noted: false,
        };
        assert!(ethics_gate(&claim).is_ok());
        assert!(data_claim_ok(true));
        assert!(!data_claim_ok(false));
        assert!(card_with_ethics(&base_card(), &claim).is_ok());
    }

    #[test]
    fn ethics_fail_modes() {
        assert_eq!(
            ethics_gate(&EthicsClaim {
                licensed: true,
                has_prod_pii: true,
                human_review: true,
                dual_use_noted: false,
            }),
            Err(EthicsErr::ProdPii)
        );
        assert_eq!(
            ethics_gate(&EthicsClaim {
                licensed: false,
                has_prod_pii: false,
                human_review: true,
                dual_use_noted: false,
            }),
            Err(EthicsErr::Unlicensed)
        );
        let mut card = base_card();
        let claim = EthicsClaim {
            licensed: true,
            has_prod_pii: false,
            human_review: true,
            dual_use_noted: true,
        };
        assert!(matches!(
            card_with_ethics(&card, &claim),
            Err(EthicsErr::Card(CardErr::Missing(_)))
        ));
        attach_ethics_field(&mut card, "lab detectors only; no surveillance deploy");
        assert!(card_with_ethics(&card, &claim).is_ok());
    }
}
