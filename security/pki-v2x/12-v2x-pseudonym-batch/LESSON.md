# 12 — V2X pseudonym batch

**DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.**

## Mental model

PSE/authorization ticket batch issue + linkage seed as opaque ids.

## Diagram

```text
  producer ──► log / queue ──► consumers
                  │
                  ├── at-most / at-least / exactly-once sketch
                  └── retention / offset commit
```

## Labs

- `12-01` — PSE batch issue (`lab_12_01_pse_batch_issue`)
- `12-02` — Linkage seed opaque (`lab_12_02_linkage_seed_opaque`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / validate / fail-closed only)?

## Standards

- **PRIMARY:** CAMP/SCMS; ETSI TS 102 941 concepts — opaque linkage only
- See also track [REFERENCES.md](../REFERENCES.md)
