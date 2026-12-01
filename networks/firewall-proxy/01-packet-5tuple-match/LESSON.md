# 01 — src/dst IP/port/proto ACL match

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

src/dst IP/port/proto ACL match.

## Diagram

```text
  packet (5-tuple)
       │
       ▼
  ordered rules ── match? ──yes──► action (allow/deny/log)
       │ no
       ▼
  next rule … → default deny
```

## Labs

- `01-01` — Five-tuple packet meta struct (`lab_01_01_five_tuple`)
- `01-02` — Match packet against ACL criteria (`lab_01_02_acl_match`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** RFC 791 / RFC 8200 / RFC 793 — IP + TCP addressing
- See also track [REFERENCES.md](../REFERENCES.md)
