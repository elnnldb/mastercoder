# Crypto — standards & RFC references

Authoritative citations for correct-use cryptography. Prefer NIST FIPS/SP and IETF RFCs over vendor blogs. Teaching stubs in this track are **not** substitutes for validated implementations.

Primary portals: [NIST CSRC](https://csrc.nist.gov/), [IETF Datatracker](https://datatracker.ietf.org/).

## Module map

| Module | Standard | Notes |
|--------|----------|-------|
| 00-threat-model | [NIST SP 800-57 Part 1 Rev. 5](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final) | Key-management recommendations; CIA/authenticity goals for crypto threat models |
| 01-hashing | [FIPS 180-4](https://csrc.nist.gov/pubs/fips/180/4/upd1/final) | Secure Hash Standard (SHA-1/SHA-2 family); prefer SHA-256+ |
| 02-mac-hmac | [FIPS 198-1](https://csrc.nist.gov/pubs/fips/198/1/final); [RFC 2104](https://datatracker.ietf.org/doc/html/rfc2104) | HMAC keyed-hashing for message authentication |
| 03-kdf | [RFC 8018](https://datatracker.ietf.org/doc/html/rfc8018); [RFC 7914](https://datatracker.ietf.org/doc/html/rfc7914); [RFC 5869](https://datatracker.ietf.org/doc/html/rfc5869); [NIST SP 800-63B](https://pages.nist.gov/800-63-3/sp800-63b.html) | PBKDF2; scrypt; HKDF extract-and-expand; password authenticator guidance |
| 04-rng | [NIST SP 800-90A Rev. 1](https://csrc.nist.gov/pubs/sp/800/90/a/r1/final); [NIST SP 800-90B](https://csrc.nist.gov/pubs/sp/800/90/b/final) | DRBG constructions; entropy-source health |
| 05-aead | [RFC 5116](https://datatracker.ietf.org/doc/html/rfc5116); [RFC 8439](https://datatracker.ietf.org/doc/html/rfc8439); [NIST SP 800-38D](https://csrc.nist.gov/pubs/sp/800/38/d/final) | AEAD interface; ChaCha20-Poly1305; AES-GCM |
| 06-nonce-misuse | [RFC 5116](https://datatracker.ietf.org/doc/html/rfc5116) §2.1; [NIST SP 800-38D](https://csrc.nist.gov/pubs/sp/800/38/d/final) | Nonce/IV uniqueness requirements for AEAD/GCM |
| 07-sign-verify | [FIPS 186-5](https://csrc.nist.gov/pubs/fips/186/5/final) | Digital Signature Standard (DSA/ECDSA/EdDSA/RSA) |
| 08-certs-pki-sketch | [RFC 5280](https://datatracker.ietf.org/doc/html/rfc5280) | Internet X.509 PKI Certificate and CRL Profile (PKIX) |
| 09-tls-mental-model | [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446) | The Transport Layer Security (TLS) Protocol Version 1.3 |
| 10-key-lifecycle | [NIST SP 800-57 Part 1 Rev. 5](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final) | Key states, rotation, compromise recovery, destruction |
| 11-sidechannel | [NIST SP 800-90B](https://csrc.nist.gov/pubs/sp/800/90/b/final); constant-time practice (industry) | Entropy/side-channel awareness; no single “constant-time RFC” |
| 12-xp-oracles | [NIST CAVP](https://csrc.nist.gov/projects/cryptographic-algorithm-validation-program) | Known-answer / algorithm-validation mindset for oracles |
| 13-production-issues | [NIST SP 800-57 Part 1 Rev. 5](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final); [RFC 5280](https://datatracker.ietf.org/doc/html/rfc5280) | Operational key/cert failure modes |
| 14-secure-protocols | [RFC 8446](https://datatracker.ietf.org/doc/html/rfc8446); [RFC 5869](https://datatracker.ietf.org/doc/html/rfc5869) | Handshake transcripts; HKDF domain separation |
| 15-kms-envelope | [NIST SP 800-57 Part 1 Rev. 5](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final); [PKCS #11](https://docs.oasis-open.org/pkcs11/pkcs11-base/v3.0/os/pkcs11-base-v3.0-os.html) (OASIS) | Envelope encryption / HSM token interfaces (industry) |
| 16-ecdsa-p256 | [FIPS 186-5](https://csrc.nist.gov/pubs/fips/186/5/final); [NIST SP 800-186](https://csrc.nist.gov/pubs/sp/800/186/final) | ECDSA; recommended elliptic curves (P-256) |
| 17-ed25519 | [RFC 8032](https://datatracker.ietf.org/doc/html/rfc8032); [FIPS 186-5](https://csrc.nist.gov/pubs/fips/186/5/final) | EdDSA / Ed25519 |
| 18-x25519-ecdh | [RFC 7748](https://datatracker.ietf.org/doc/html/rfc7748); [RFC 5869](https://datatracker.ietf.org/doc/html/rfc5869) | X25519 ECDH; always HKDF (or equivalent) after agreement |
| 19-ecc-threat-model | [NIST SP 800-186](https://csrc.nist.gov/pubs/sp/800/186/final); [FIPS 186-5](https://csrc.nist.gov/pubs/fips/186/5/final) | Curve selection, validation, and ECC misuse awareness |

## Cross-cutting

| Topic | Standard | Notes |
|-------|----------|-------|
| AES | [FIPS 197](https://csrc.nist.gov/pubs/fips/197/final) | Advanced Encryption Standard |
| Key wrap / modes | [NIST SP 800-38F](https://csrc.nist.gov/pubs/sp/800/38/f/final) | AES key wrap |
| Password auth | [NIST SP 800-63B](https://pages.nist.gov/800-63-3/sp800-63b.html) | Verifier storage, rate limits, authenticator types |
| Crypto modules | [FIPS 140-3](https://csrc.nist.gov/pubs/fips/140/3/final) | Security requirements for cryptographic modules |
