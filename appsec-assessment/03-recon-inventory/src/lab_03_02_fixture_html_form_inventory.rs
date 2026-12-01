//! Lab 03-02 — HTML form inventory (fixture YOU provide)
//!
//! **WHY:** Surface forms/actions from a static HTML fixture for review — not crawling live sites.
//! **WORKED EXAMPLE:** extract action= and method= attributes with a tiny parser.
//! **HARD MODE:** Wipe; rebuild form extractor.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlForm {
    pub method: String,
    pub action: String,
}

pub const HTML_FIXTURE: &str = r#"
<html><body>
<form method="POST" action="/login">...</form>
<form method="get" action="/search">...</form>
<form action="/upload" method="POST">...</form>
</body></html>
"#;

fn attr(tag: &str, name: &str) -> Option<String> {
    let key = format!("{name}=\"");
    let lower = tag.to_lowercase();
    let key_l = key.to_lowercase();
    let idx = lower.find(&key_l)?;
    let rest = &tag[idx + key.len()..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

pub fn inventory_forms(html: &str) -> Vec<HtmlForm> {
    let lower = html.to_lowercase();
    let mut out = Vec::new();
    let mut search_from = 0;
    while let Some(rel) = lower[search_from..].find("<form") {
        let start = search_from + rel;
        let Some(end_rel) = lower[start..].find('>') else {
            break;
        };
        let end = start + end_rel;
        let tag = &html[start..=end];
        let method = attr(tag, "method")
            .unwrap_or_else(|| "GET".into())
            .to_uppercase();
        let action = attr(tag, "action").unwrap_or_else(|| "/".into());
        out.push(HtmlForm { method, action });
        search_from = end + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_three_forms() {
        let forms = inventory_forms(HTML_FIXTURE);
        assert_eq!(forms.len(), 3);
        assert_eq!(
            forms[0],
            HtmlForm {
                method: "POST".into(),
                action: "/login".into()
            }
        );
        assert_eq!(forms[1].method, "GET");
        assert_eq!(forms[2].action, "/upload");
    }
}
