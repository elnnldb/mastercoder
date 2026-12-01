# 00 — SCA product mindset

**DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.**

Host-testable SCA / OSS-risk product engineering in Rust (fixtures/mocks).
Outcome: Inventory → match → policy → gate; fail-closed release.

## Mental model

SCA product mindset.

## Diagram

```text
  lockfile / image / AI file
           |
           v
      inventory IR
           |
           v
   match (CVE / license / KB)
           |
           v
        policy
           |
           v
   gate (fail-closed release)
```

## Labs

- `00-01` — SCA pipeline stages (`lab_00_01_pipeline_stages`)
- `00-02` — Fail-closed release (`lab_00_02_fail_closed_release`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
