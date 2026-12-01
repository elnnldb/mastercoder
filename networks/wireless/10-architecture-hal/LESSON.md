# 10 — Architecture / HAL

Radio driver ports and DIP scan backends.

## Diagram

```text
  authorized scope
       │
       ▼
  discover → test → evidence
       │
       ▼
  finding (severity / CVSS sketch) → retest
```

## Labs

- `10-01` — Driver port
- `10-02` — DIP scan

```bash
make lab ID=10-01
```

## Checkpoint

1. Why vtables for radios?
2. How do you unit-test scan without silicon?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (wireless HAL)
- See also track [REFERENCES.md](../REFERENCES.md)
