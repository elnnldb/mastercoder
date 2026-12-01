//! JWT structure + alg allowlist + iss/aud/exp/sub fail-closed + HMAC sketch.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY.
//! Host-testable sketches — no real IdP. Test-only secret — not a production JWT library.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdTokenClaims {
    pub iss: String,
    pub aud: Vec<String>,
    pub exp: u64,
    pub sub: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidateError {
    Malformed,
    AlgNotAllowed,
    BadIss,
    BadAud,
    Expired,
    EmptySub,
    BadSignature,
}

pub fn split_jwt(token: &str) -> Result<[&str; 3], ValidateError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty()) {
        return Err(ValidateError::Malformed);
    }
    Ok([parts[0], parts[1], parts[2]])
}

/// Tiny `"alg":"..."` extractor from a JSON object sketch (not a full parser).
pub fn parse_alg(header_json: &str) -> Result<&str, ValidateError> {
    let key = "\"alg\"";
    let idx = header_json.find(key).ok_or(ValidateError::Malformed)?;
    let after = &header_json[idx + key.len()..];
    let after = after.trim_start().trim_start_matches(':').trim_start();
    let after = after.strip_prefix('"').ok_or(ValidateError::Malformed)?;
    let end = after.find('"').ok_or(ValidateError::Malformed)?;
    let alg = &after[..end];
    if alg.is_empty() {
        return Err(ValidateError::Malformed);
    }
    Ok(alg)
}

pub fn alg_allowed(alg: &str, allowlist: &[&str]) -> Result<(), ValidateError> {
    if allowlist.iter().any(|a| *a == alg) {
        Ok(())
    } else {
        Err(ValidateError::AlgNotAllowed)
    }
}

pub fn validate_iss_aud(
    claims: &IdTokenClaims,
    expected_iss: &str,
    expected_aud: &str,
) -> Result<(), ValidateError> {
    if claims.iss != expected_iss {
        return Err(ValidateError::BadIss);
    }
    if !claims.aud.iter().any(|a| a == expected_aud) {
        return Err(ValidateError::BadAud);
    }
    Ok(())
}

pub fn validate_exp_sub(claims: &IdTokenClaims, now: u64) -> Result<(), ValidateError> {
    if claims.sub.trim().is_empty() {
        return Err(ValidateError::EmptySub);
    }
    if claims.exp <= now {
        return Err(ValidateError::Expired);
    }
    Ok(())
}

/// Minimal SHA-256 (lab sketch — not a crypto product).
fn sha256(message: &[u8]) -> [u8; 32] {
    fn rotr(x: u32, n: u32) -> u32 {
        (x >> n) | (x << (32 - n))
    }
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let bit_len = (message.len() as u64) * 8;
    let mut data = message.to_vec();
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in data.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >> 3);
            let s1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];
        for i in 0..64 {
            let s1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..(i + 1) * 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut k = if key.len() > BLOCK {
        sha256(key).to_vec()
    } else {
        key.to_vec()
    };
    k.resize(BLOCK, 0);
    let mut ipad = [0u8; BLOCK];
    let mut opad = [0u8; BLOCK];
    for i in 0..BLOCK {
        ipad[i] = k[i] ^ 0x36;
        opad[i] = k[i] ^ 0x5c;
    }
    let mut inner = Vec::with_capacity(BLOCK + message.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(message);
    let ih = sha256(&inner);
    let mut outer = Vec::with_capacity(BLOCK + 32);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&ih);
    sha256(&outer)
}

pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut d = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        d |= x ^ y;
    }
    d == 0
}

/// Test-only secret — never ship as a real signing key.
pub const TEST_SECRET: &[u8] = b"iam-identity-lab-test-secret-only";

pub fn verify_hs256_sketch(signing_input: &str, provided_mac: &[u8; 32]) -> bool {
    let expect = hmac_sha256(TEST_SECRET, signing_input.as_bytes());
    ct_eq(&expect, provided_mac)
}

#[derive(Debug, Clone)]
pub struct ValidatorConfig<'a> {
    pub allowlist: &'a [&'a str],
    pub expected_iss: &'a str,
    pub expected_aud: &'a str,
}

/// Fail-closed gate: structure → alg → claims. HMAC verified separately when alg is HS256.
pub fn validate_structure_alg_claims(
    token: &str,
    header_json: &str,
    claims: &IdTokenClaims,
    cfg: &ValidatorConfig<'_>,
    now: u64,
) -> Result<(), ValidateError> {
    let _ = split_jwt(token)?;
    let alg = parse_alg(header_json)?;
    alg_allowed(alg, cfg.allowlist)?;
    validate_iss_aud(claims, cfg.expected_iss, cfg.expected_aud)?;
    validate_exp_sub(claims, now)?;
    Ok(())
}

pub fn validate_with_hs256(
    token: &str,
    header_json: &str,
    claims: &IdTokenClaims,
    cfg: &ValidatorConfig<'_>,
    now: u64,
    mac: &[u8; 32],
) -> Result<(), ValidateError> {
    validate_structure_alg_claims(token, header_json, claims, cfg, now)?;
    let alg = parse_alg(header_json)?;
    if alg != "HS256" {
        return Err(ValidateError::AlgNotAllowed);
    }
    let parts = split_jwt(token)?;
    let signing_input = format!("{}.{}", parts[0], parts[1]);
    if !verify_hs256_sketch(&signing_input, mac) {
        return Err(ValidateError::BadSignature);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_claims() -> IdTokenClaims {
        IdTokenClaims {
            iss: "https://idp.example".into(),
            aud: vec!["client-a".into(), "client-b".into()],
            exp: 9_999,
            sub: "u-1".into(),
        }
    }

    fn cfg() -> ValidatorConfig<'static> {
        ValidatorConfig {
            allowlist: &["HS256", "RS256"],
            expected_iss: "https://idp.example",
            expected_aud: "client-a",
        }
    }

    #[test]
    fn splits_and_rejects_malformed() {
        assert!(split_jwt("a.b.c").is_ok());
        assert_eq!(split_jwt("a.b"), Err(ValidateError::Malformed));
        assert_eq!(split_jwt("a..c"), Err(ValidateError::Malformed));
    }

    #[test]
    fn alg_allowlist_rejects_none() {
        assert_eq!(parse_alg(r#"{"alg":"HS256","typ":"JWT"}"#).unwrap(), "HS256");
        assert!(alg_allowed("HS256", &["HS256"]).is_ok());
        assert_eq!(
            alg_allowed("none", &["HS256", "RS256"]),
            Err(ValidateError::AlgNotAllowed)
        );
    }

    #[test]
    fn claims_fail_closed() {
        let c = sample_claims();
        assert!(validate_iss_aud(&c, "https://idp.example", "client-a").is_ok());
        assert_eq!(
            validate_iss_aud(&c, "https://evil", "client-a"),
            Err(ValidateError::BadIss)
        );
        assert_eq!(
            validate_iss_aud(&c, "https://idp.example", "client-z"),
            Err(ValidateError::BadAud)
        );
        assert_eq!(
            validate_exp_sub(&c, 9_999),
            Err(ValidateError::Expired)
        );
        let empty = IdTokenClaims {
            sub: " ".into(),
            ..sample_claims()
        };
        assert_eq!(validate_exp_sub(&empty, 1), Err(ValidateError::EmptySub));
    }

    #[test]
    fn hmac_roundtrip_test_secret() {
        let mac = hmac_sha256(TEST_SECRET, b"hdr.payload");
        assert!(verify_hs256_sketch("hdr.payload", &mac));
        let mut bad = mac;
        bad[0] ^= 0xff;
        assert!(!verify_hs256_sketch("hdr.payload", &bad));
    }

    #[test]
    fn full_hs256_gate_ok() {
        let token = "hdr.pay.sig";
        let header = r#"{"alg":"HS256","typ":"JWT"}"#;
        let mac = hmac_sha256(TEST_SECRET, b"hdr.pay");
        assert!(validate_with_hs256(token, header, &sample_claims(), &cfg(), 100, &mac).is_ok());
    }

    #[test]
    fn full_gate_rejects_bad_sig() {
        let token = "hdr.pay.sig";
        let header = r#"{"alg":"HS256"}"#;
        let mut mac = hmac_sha256(TEST_SECRET, b"hdr.pay");
        mac[1] ^= 0x01;
        assert_eq!(
            validate_with_hs256(token, header, &sample_claims(), &cfg(), 100, &mac),
            Err(ValidateError::BadSignature)
        );
    }

    #[test]
    fn sha256_empty_known() {
        let h = sha256(b"");
        assert_eq!(
            h,
            [
                0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f,
                0xb9, 0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b,
                0x78, 0x52, 0xb8, 0x55
            ]
        );
    }
}
