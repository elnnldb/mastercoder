# 09 — Scenario: supply-chain integrity

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

## Mental model

Integrity detections. Never malicious package construction.

## Diagram

```text
  message ──► H ──► digest
                 │
                 └── integrity / fingerprint (not encryption)
```

## Labs

- `09-01` — Dependency lock / hash integrity (`lab_09_01_dependency_integrity`)
- `09-02` — CI integrity detection fixtures (`lab_09_02_ci_integrity`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized purple / defense only)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Supply-chain integrity; SLSA-like ideas — detections only
- See also track [REFERENCES.md](../REFERENCES.md)
