# 19 — ECC threat model (awareness as data/tests)

## Mental model

```
Choose curves for risk profile, not fashion.
Validate public keys; never reuse ECDSA nonces; prefer prime-order / vetted APIs.
This module is checklists + tables — no attack implementations.
```

## Rules that matter

1. Prefer Ed25519 / X25519 for greenfield apps; P-256 when interop/FIPS demands it.
2. Reject weak / experimental curves in production without expert review.
3. Public-key validation is mandatory for ECDH/ECDSA inputs from the network.
4. ECDSA nonce reuse is catastrophic — use libraries that handle nonce generation.
5. Small-subgroup concerns: use libraries that clamp / validate (do not DIY attacks).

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

- `19-01` — curve choice matrix (data + tests)
- `19-02` — pubkey validation checklist + nonce / subgroup awareness (data + tests)

```bash
make lab 19-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. When is P-256 the right choice over Ed25519?
2. Name three checks before accepting a peer public key.
3. What fails if an ECDSA nonce is reused?

## Standards

- Primary: NIST SP 800-186 / FIPS 186-5 (ECC curve selection)
- Full map: [REFERENCES.md](../REFERENCES.md)
