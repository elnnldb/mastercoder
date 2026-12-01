//! Lab 06-02 — Label sets
//!
//! **WHY:** Labels identify series; order-normalized keys matter for identity.
//! **WORKED EXAMPLE:** LabelSet sorted join as series key fragment.
//! **HARD MODE:** Wipe; rebuild label encoding.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    pub name: String,
    pub value: String,
}

pub fn encode_labels(mut labels: Vec<Label>) -> String {
    labels.sort_by(|a, b| a.name.cmp(&b.name));
    labels
        .into_iter()
        .map(|l| format!("{}=\"{}\"", l.name, l.value))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn series_key(name: &str, labels: Vec<Label>) -> String {
    let enc = encode_labels(labels);
    if enc.is_empty() {
        name.to_string()
    } else {
        format!("{name}{{{enc}}}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_label_names() {
        let labels = vec![
            Label {
                name: "method".into(),
                value: "GET".into(),
            },
            Label {
                name: "code".into(),
                value: "200".into(),
            },
        ];
        assert_eq!(encode_labels(labels), "code=\"200\",method=\"GET\"");
    }

    #[test]
    fn series_key_with_labels() {
        let k = series_key(
            "http_requests_total",
            vec![Label {
                name: "method".into(),
                value: "GET".into(),
            }],
        );
        assert_eq!(k, "http_requests_total{method=\"GET\"}");
    }
}
