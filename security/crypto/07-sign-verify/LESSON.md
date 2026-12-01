# 07 — Asymmetric sign/verify

## Mental model

```
Toy RSA with tiny primes teaches equations — never use tiny primes in prod.
```

## Rules that matter

1. hash-then-sign teaching model.
2. Production: Ed25519 / RSA-PSS via `ring` or OS crypto.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  see `src/lab_*.rs`
```

## Labs

- `07-01` / `07-02` — see `src/lab_*.rs`

```bash
make lab 07-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: FIPS 186-5 (Digital Signature Standard)
- Full map: [REFERENCES.md](../REFERENCES.md)
