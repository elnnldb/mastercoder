# 16 — ECDSA P-256 (via `ring`)

## Mental model

```
ECDSA P-256 = NIST secp256r1 signatures (ASN.1 DER form here).
Keygen → PKCS#8 persist → sign with CSPRNG nonce → verify with UnparsedPublicKey.
```

## Rules that matter

1. Use a vetted library (`ring`) — never roll custom curve math for production.
2. ECDSA needs a fresh, unpredictable nonce every signature; reuse leaks the private key.
3. Prefer Ed25519 when you control both ends and want simpler misuse resistance.
4. Teaching stubs that invent ECC arithmetic are **NOT FOR PROD**.

## Diagram

```text
  inputs (key, msg, nonce)
       │
       ▼
  primitive
       │
       ▼
  tag / ciphertext / shared secret
```

## Labs

- `16-01` — P-256 keygen + public-key export
- `16-02` — sign / verify round-trip + tamper reject

```bash
make lab 16-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why does ECDSA signing take a `SecureRandom` while Ed25519 does not?
2. What encoding does `ECDSA_P256_SHA256_ASN1` use for signatures?
3. Why is homemade P-256 arithmetic a production risk?

## Standards

- Primary: FIPS 186-5 / NIST SP 800-186 (ECDSA P-256)
- Full map: [REFERENCES.md](../REFERENCES.md)
