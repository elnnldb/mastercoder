# 14 — Log artifact normalize

**AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  acquire image
       │
       ▼
  verify hash
       │
       ▼
  parse / carve / timeline
```

## Labs

- `14-01` — Syslog / EVTX-like fields (`lab_14_01_syslog_fields`)
- `14-02` — Canonical LogEvent (`lab_14_02_canonical_log_event`)

```bash
make lab 14-01
# or: cargo test -p m14_log_artifact_normalize --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** NIST SP 800-61 / 800-86 log normalization
- See also track [REFERENCES.md](../REFERENCES.md)
