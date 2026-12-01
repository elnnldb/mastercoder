# 01 — Chain of custody

**AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.**

Custody logs prove who held evidence, when, and why—courts and IR playbooks treat gaps as integrity failures. An append-only transfer gate blocks silent reassignment; without it, “someone had the disk” becomes an admissibility and trust collapse.

## Mental model

Append-only custody log with gated transfers between custodians.

## Diagram

```text
  SEIZE / CREATE
       │
       ▼
  ┌─────────────────┐
  │ custody record  │  hash, actor, ts, reason
  │ (append-only)   │
  └────────┬────────┘
           │
           ▼
  TRANSFER request (from → to)
           │
           ├── gate fail ──► REJECT (log stays put)
           │
           └── gate ok ──► APPEND transfer entry
                              │
                              ▼
                         new custodian
                              │
                              ▼
                         RELEASE / ARCHIVE
```

## Labs

- `01-01` — Append-only custody log (`lab_01_01_custody_log_append`)
- `01-02` — Custody transfer gate (`lab_01_02_transfer_gate`)

```bash
make lab 01-01
# or: cargo test -p m01_chain_of_custody --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** ISO/IEC 27037; ACPO Good Practice — custody
- See also track [REFERENCES.md](../REFERENCES.md)
