pub fn deny_reason(
    digest_pin: bool,
    nonroot: bool,
    privileged: bool,
    health: bool,
) -> &'static str {
    if !digest_pin {
        return "need-digest";
    }
    if !nonroot {
        return "need-nonroot";
    }
    if privileged {
        return "no-privileged";
    }
    if !health {
        return "need-health";
    }
    "ok"
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn d() { assert_eq!(deny_reason(false, true, false, true), "need-digest"); }
    #[test]
    fn ok() { assert_eq!(deny_reason(true, true, false, true), "ok"); }
}
