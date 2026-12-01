//! Lab 11-03 — ISP
//!
//! # Learn the hard way
//!
//! Narrow traits (`Read`/`Write`) beat god traits. Callers depend only on
//! what they use — otherwise every mock implements junk methods.

pub trait Reader {
    fn read(&self) -> String;
}

pub trait Writer {
    fn write(&mut self, s: &str);
}

pub struct Mem {
    pub buf: String,
}

impl Reader for Mem {
    fn read(&self) -> String {
        self.buf.clone()
    }
}

impl Writer for Mem {
    fn write(&mut self, s: &str) {
        self.buf = s.to_string();
    }
}

pub fn pipe(r: &impl Reader, w: &mut impl Writer) {
    w.write(&r.read());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isp_pipe() {
        let r = Mem { buf: "hi".into() };
        let mut w = Mem { buf: String::new() };
        pipe(&r, &mut w);
        assert_eq!(w.buf, "hi");
    }
}
