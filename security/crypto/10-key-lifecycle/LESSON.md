# 10 — Key lifecycle / rotation

## Mental model

```
Dual-key verify window during rotation; revoke old.
```

## Rules that matter

1. Seal with current; verify with current+previous.
2. Drop previous after grace period.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  generate → wrap/store → use → rotate → revoke/destroy
       │                              │
       └──── compromise → emergency revoke
```

## Labs

- `10-01` / `10-02` — see `src/lab_*.rs`

```bash
make lab 10-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: NIST SP 800-57 Part 1 Rev. 5 (key lifecycle)
- Full map: [REFERENCES.md](../REFERENCES.md)
