//! Lab 02-01 — Toy SELECT AST
//!
//! **WHY:** Engines parse SQL into a structured tree before planning.
//! **WORKED EXAMPLE:** Build and pretty-print a minimal Select AST.
//! **HARD MODE:** Wipe; rebuild Select + render.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Select {
    pub columns: Vec<String>,
    pub from: String,
    pub where_clause: Option<Pred>,
    pub order_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pred {
    pub column: String,
    pub op: Cmp,
    pub value: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    Eq,
    Gt,
    Lt,
}

impl Select {
    pub fn render(&self) -> String {
        let cols = if self.columns.is_empty() {
            "*".into()
        } else {
            self.columns.join(", ")
        };
        let mut s = format!("SELECT {} FROM {}", cols, self.from);
        if let Some(p) = &self.where_clause {
            let op = match p.op {
                Cmp::Eq => "=",
                Cmp::Gt => ">",
                Cmp::Lt => "<",
            };
            s.push_str(&format!(" WHERE {} {} {}", p.column, op, p.value));
        }
        if let Some(o) = &self.order_by {
            s.push_str(&format!(" ORDER BY {}", o));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_star() {
        let q = Select {
            columns: vec![],
            from: "users".into(),
            where_clause: None,
            order_by: None,
        };
        assert_eq!(q.render(), "SELECT * FROM users");
    }

    #[test]
    fn renders_where_order() {
        let q = Select {
            columns: vec!["id".into(), "name".into()],
            from: "t".into(),
            where_clause: Some(Pred {
                column: "id".into(),
                op: Cmp::Gt,
                value: 10,
            }),
            order_by: Some("name".into()),
        };
        assert_eq!(q.render(), "SELECT id, name FROM t WHERE id > 10 ORDER BY name");
    }

    #[test]
    fn eq_predicate() {
        let q = Select {
            columns: vec!["a".into()],
            from: "r".into(),
            where_clause: Some(Pred {
                column: "a".into(),
                op: Cmp::Eq,
                value: 1,
            }),
            order_by: None,
        };
        assert!(q.render().contains("WHERE a = 1"));
    }
}
