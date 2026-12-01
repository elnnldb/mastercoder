# 06 — HTTP method/path allowlist

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

HTTP method/path allowlist.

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

- `06-01` — HTTP method allowlist (`lab_06_01_http_method_allow`)
- `06-02` — HTTP path allowlist (`lab_06_02_path_allowlist`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** RFC 7230 / RFC 9110 — HTTP semantics
- See also track [REFERENCES.md](../REFERENCES.md)
