pub fn merge_env(base: &[String], over: &[String]) -> Vec<String> {
    let mut out = base.to_vec();
    for o in over {
        let key = o.split('=').next().unwrap_or("");
        if let Some(i) = out.iter().position(|e| e.split('=').next() == Some(key)) {
            out[i] = o.clone();
        } else {
            out.push(o.clone());
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn override_key() {
        let b = vec!["A=1".into(), "B=2".into()];
        let o = vec!["B=9".into()];
        assert_eq!(merge_env(&b, &o), vec!["A=1", "B=9"]);
    }
}
