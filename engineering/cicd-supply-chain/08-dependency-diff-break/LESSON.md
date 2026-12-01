# 08 — Dependency diff break

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

SemVer major bumps are breaking; CI can block until explicitly allowed.

## Mental model

semver major blocks

## Diagram

```text
  old ver ──► new ver
        │
        ▼
   major(new) > major(old)?
        │ yes → BREAK (block)
        │ no  → OK
```

## Labs

- `08-01` — SemVer major parse (`lab_08_01_semver_major`)
- `08-02` — Major bump blocks (`lab_08_02_major_blocks`)

```bash
make lab 08-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** SemVer 2.0.0 — major = breaking
- See also track [REFERENCES.md](../REFERENCES.md)
