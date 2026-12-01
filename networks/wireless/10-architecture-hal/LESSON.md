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

## Standards

- **PRIMARY:** Industry practice (wireless HAL)
- See also track [REFERENCES.md](../REFERENCES.md)
