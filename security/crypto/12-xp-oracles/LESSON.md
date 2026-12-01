# 12 — XP / testing oracles

## Mental model

```
Property: open(seal(m))==m; tamper fails.
```

## Rules that matter

1. Oracles as tests.
2. Prefer property checks on AEAD contracts.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  see `src/lab_*.rs`
```

## Labs

- `12-01` / `12-02` — see `src/lab_*.rs`

```bash
make lab 12-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: NIST CAVP (algorithm validation / known-answer mindset)
- Full map: [REFERENCES.md](../REFERENCES.md)
