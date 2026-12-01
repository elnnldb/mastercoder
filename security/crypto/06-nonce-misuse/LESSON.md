# 06 — Nonce / IV misuse

## Mental model

```
Nonce reuse under the same key destroys security for many modes.
```

## Rules that matter

1. Detect and refuse duplicates per key id.
2. Prefer random 96–128-bit nonces or careful counters.
3. Teaching stubs carry **NOT FOR PROD** warnings.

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

- `06-01` / `06-02` — see `src/lab_*.rs`

```bash
make lab 06-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: RFC 5116 §2.1 / NIST SP 800-38D (nonce uniqueness)
- Full map: [REFERENCES.md](../REFERENCES.md)
