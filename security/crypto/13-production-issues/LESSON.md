# 13 — Production issues

## Mental model

```
Keys in logs, RNG failures, clock skew break security assumptions.
```

## Rules that matter

1. Redact + fail closed.
2. Never silently weaken CSPRNG.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  see `src/lab_*.rs`
```

## Labs

- `13-01` / `13-02` — see `src/lab_*.rs`

```bash
make lab 13-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: NIST SP 800-57 Part 1 Rev. 5 (operational key failures)
- Full map: [REFERENCES.md](../REFERENCES.md)
