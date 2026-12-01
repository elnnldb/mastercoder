# 10 — signature id match on synthetic request fields

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

signature id match on synthetic request fields.

## Labs

- `10-01` — WAF signature id match (`lab_10_01_signature_id`)
- `10-02` — Match synthetic request fields (`lab_10_02_request_fields`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** Defensive WAF rule eval — NOT evasion
- See also track [REFERENCES.md](../REFERENCES.md)
