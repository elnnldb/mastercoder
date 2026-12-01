# 11 — Side-channel awareness

## Mental model

```
Timing leaks via early-exit compare; use constant-time compare.
```

## Rules that matter

1. Awareness — not a full SCA lab.
2. `ring::constant_time` for authenticators.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  see `src/lab_*.rs`
```

## Labs

- `11-01` / `11-02` — see `src/lab_*.rs`

```bash
make lab 11-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: NIST SP 800-90B (entropy) + constant-time practice
- Full map: [REFERENCES.md](../REFERENCES.md)
