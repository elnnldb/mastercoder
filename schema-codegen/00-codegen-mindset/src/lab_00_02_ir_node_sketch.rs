//! Lab 00-02 — IR node sketch between schema and emit
//!
//! **WHY:** Emitters should not parse ASN.1; they walk a language-neutral IR.
//! **WORKED EXAMPLE:** INTEGER field "age" → IrType::Integer under Sequence "Person".
//! **HARD MODE:** Rebuild IrType / IrNode; explain why IR ≠ AST.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IrType {
    Integer,
    OctetString,
    Boolean,
    Sequence(Vec<IrField>),
    Named(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrField {
    pub name: String,
    pub ty: IrType,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrNode {
    pub type_name: String,
    pub ty: IrType,
}

pub fn sequence(type_name: &str, fields: Vec<IrField>) -> IrNode {
    IrNode {
        type_name: type_name.to_string(),
        ty: IrType::Sequence(fields),
    }
}

pub fn field_names(node: &IrNode) -> Vec<&str> {
    match &node.ty {
        IrType::Sequence(fs) => fs.iter().map(|f| f.name.as_str()).collect(),
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn person_ir() {
        let person = sequence(
            "Person",
            vec![
                IrField {
                    name: "age".into(),
                    ty: IrType::Integer,
                    optional: false,
                },
                IrField {
                    name: "name".into(),
                    ty: IrType::OctetString,
                    optional: true,
                },
            ],
        );
        assert_eq!(person.type_name, "Person");
        assert_eq!(field_names(&person), vec!["age", "name"]);
        match &person.ty {
            IrType::Sequence(fs) => {
                assert!(!fs[0].optional);
                assert!(fs[1].optional);
            }
            _ => panic!("expected sequence"),
        }
    }
}
