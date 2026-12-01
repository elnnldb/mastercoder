# 02 — first-match + default deny

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

first-match + default deny.

## Labs

- `02-01` — First-match ACL evaluation (`lab_02_01_first_match`)
- `02-02` — Default deny when no rule matches (`lab_02_02_default_deny`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** NIST SP 800-41 — ordered ACL / default deny
- See also track [REFERENCES.md](../REFERENCES.md)
