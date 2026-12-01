# 16 — Detection promote / FP loop

**AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.**

Candidate detections that skip staging or ignore false-positive rate burn on-call and train analysts to ignore alerts.

## Mental model

- Candidate Sigma/YARA-like rule enters **staging**.
- FP rate is measured against fixtures / shadow traffic.
- Promote to **prod** only if staging + FP gate pass.

## Diagram

```text
  detect (candidate rule)
         │
         ▼
      stage
         │
         ▼
     FP check ──► rate > max? ──► BLOCK
         │
         │ ok
         ▼
        prod
```

## Labs

- `16-01` — Candidate → staging → prod promote gate (`lab_16_01_promote_gate`)
- `16-02` — FP rate threshold blocks promote (`lab_16_02_fp_rate_threshold`)

```bash
make lab 16-01
```

## Checkpoint

1. Why is promote forbidden from a non-staging state?
2. How is FP rate computed from TP/FP counts?
3. What should happen operationally when the gate blocks?

## Standards

- **PRIMARY:** Detection engineering practice; Sigma-like rule lifecycle (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
