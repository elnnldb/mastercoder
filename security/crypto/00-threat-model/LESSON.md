# 00 — Threat model for crypto

## Mental model

```
Crypto goals map to threats: eavesdropper, forger, offline cracker.
```

## Rules that matter

1. List assets before picking AES-GCM.
2. Prefer vetted libraries (`ring`, OS TLS) for production.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  asset / DFD
       │
       ▼
  STRIDE / abuse cases
       │
       ▼
  controls → verify in CI / review
```

## Labs

- `00-01` / `00-02` — see `src/lab_*.rs`

```bash
make lab 00-01
# or: cargo test -p <crate>
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: NIST SP 800-57 Part 1 Rev. 5 (key management / crypto goals)
- Full map: [REFERENCES.md](../REFERENCES.md)
