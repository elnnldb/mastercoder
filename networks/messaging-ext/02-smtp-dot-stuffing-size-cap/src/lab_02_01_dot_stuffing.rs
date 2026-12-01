//! Lab 02-01 — SMTP DATA dot-stuffing
//!
//! **WHY:** Lines starting with '.' must be stuffed so terminator ".\r\n" is unambiguous.
//! **WORKED EXAMPLE:** Stuff/unstuff golden bytes; terminator stays single '.' line.
//! **HARD MODE:** Wipe; rebuild — interop only, not injection PoCs.

pub fn stuff(body: &str) -> String {
    let mut out = String::new();
    for line in body.split_inclusive('\n') {
        if line.starts_with('.') {
            out.push('.');
        }
        out.push_str(line);
    }
    out
}

pub fn unstuff(stuffed: &str) -> String {
    let mut out = String::new();
    for line in stuffed.split_inclusive('\n') {
        if let Some(rest) = line.strip_prefix("..") {
            out.push('.');
            out.push_str(rest);
        } else {
            out.push_str(line);
        }
    }
    out
}

pub fn is_data_terminator(line: &str) -> bool {
    matches!(line, ".\r\n" | ".\n" | ".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_round_trip() {
        let raw = "hello\n.secret\nbye\n";
        let stuffed = stuff(raw);
        assert_eq!(stuffed, "hello\n..secret\nbye\n");
        assert_eq!(unstuff(&stuffed), raw);
    }

    #[test]
    fn terminator_is_single_dot_line() {
        assert!(is_data_terminator(".\r\n"));
        assert!(!is_data_terminator("..\r\n"));
        assert!(!is_data_terminator(".not-end\r\n"));
    }
}
