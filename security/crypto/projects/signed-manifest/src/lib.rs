//! Hash file list + teaching HMAC seal (not production KDF).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub fn file_digest(path: &str, content: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    content.hash(&mut h);
    h.finish()
}

pub fn hmac_toy(key: &[u8], msg: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    msg.hash(&mut h);
    key.len().hash(&mut h);
    h.finish()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub entries: Vec<(String, u64)>,
    pub seal: u64,
}

pub fn seal(key: &[u8], files: &[(String, Vec<u8>)]) -> Result<Manifest, &'static str> {
    if key.is_empty() { return Err("empty-key"); }
    if files.is_empty() { return Err("empty-files"); }
    let mut entries = Vec::new();
    let mut blob = Vec::new();
    for (p, c) in files {
        if p.is_empty() { return Err("empty-path"); }
        let d = file_digest(p, c);
        entries.push((p.clone(), d));
        blob.extend_from_slice(&d.to_be_bytes());
    }
    Ok(Manifest { entries, seal: hmac_toy(key, &blob) })
}

pub fn verify(key: &[u8], m: &Manifest, files: &[(String, Vec<u8>)]) -> Result<(), &'static str> {
    let again = seal(key, files)?;
    if again.seal != m.seal || again.entries != m.entries { return Err("tamper"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let files = vec![("a.txt".into(), b"hi".to_vec())];
        let m = seal(b"secret", &files).unwrap();
        assert!(verify(b"secret", &m, &files).is_ok());
        assert_eq!(verify(b"secret", &m, &[("a.txt".into(), b"no".to_vec())]), Err("tamper"));
    }
}
