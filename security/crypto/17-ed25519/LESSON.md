# 17 — Ed25519 (via `ring`)

## Mental model

```
Ed25519 = Edwards-curve signature scheme (RFC 8032).
Deterministic signing (no external nonce) → fewer footguns than ECDSA.
```

## Rules that matter

1. Prefer Ed25519 when both peers speak it — simpler API, misuse-resistant.
2. Still use a vetted library; do not implement curve25519 arithmetic yourself for prod.
3. Public key is 32 bytes; signature is 64 bytes.
4. Persist private material as PKCS#8; never log seeds.

## Diagram

```text
  Ed25519 keygen + public-key export
       │
       ▼
  sign / verify + tamper reject
```

## Labs

- `17-01` — Ed25519 keygen + public-key export
- `17-02` — sign / verify + tamper reject

```bash
make lab 17-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why is Ed25519 signing deterministic helpful operationally?
2. How long is an Ed25519 public key? Signature?
3. When might you still choose P-256 (interop / FIPS ecosystem)?

## Standards

- Primary: RFC 8032 (Ed25519)
- Full map: [REFERENCES.md](../REFERENCES.md)
