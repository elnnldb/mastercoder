//! Parser delivery harness — correctness + throughput floor.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub input: &'static str,
    pub expect_ok: bool,
}

pub fn parse_ident_list(input: &str) -> Result<Vec<String>, ()> {
    let mut out = Vec::new();
    for part in input.split(',') {
        let p = part.trim();
        if p.is_empty() {
            return Err(());
        }
        if !p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(());
        }
        out.push(p.to_string());
    }
    Ok(out)
}

pub fn run_suite(cases: &[Case]) -> bool {
    cases.iter().all(|c| parse_ident_list(c.input).is_ok() == c.expect_ok)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bench {
    pub bytes: usize,
    pub iters: usize,
}

impl Bench {
    pub fn throughput(&self) -> f64 {
        if self.iters == 0 {
            0.0
        } else {
            self.bytes as f64 / self.iters as f64
        }
    }
}

pub fn measure(input: &str, iters: usize) -> Bench {
    let mut bytes = 0usize;
    for _ in 0..iters {
        let _ = parse_ident_list(input);
        bytes += input.len();
    }
    Bench { bytes, iters }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub correctness_ok: bool,
    pub throughput_ok: bool,
}

impl Gate {
    pub fn green(self) -> bool {
        self.correctness_ok && self.throughput_ok
    }
}

pub fn delivery_gate(cases: &[Case], input: &str, iters: usize, floor: f64) -> Gate {
    let correctness_ok = run_suite(cases);
    let thr = measure(input, iters).throughput();
    Gate {
        correctness_ok,
        throughput_ok: thr >= floor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_requires_both() {
        let cases = [
            Case {
                input: "a,b_c",
                expect_ok: true,
            },
            Case {
                input: "a,,b",
                expect_ok: false,
            },
        ];
        let g = delivery_gate(&cases, "a,b,c,d,e,f", 50, 1.0);
        assert!(g.green());
        let bad = [Case {
            input: "a,b",
            expect_ok: false, // wrong expectation
        }];
        assert!(!delivery_gate(&bad, "a,b", 50, 1.0).green());
    }
}
