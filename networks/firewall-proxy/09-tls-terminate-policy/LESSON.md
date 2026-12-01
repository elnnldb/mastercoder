# 09 — SNI allowlist / cipher policy as data

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable rule engines and proxy pipeline sketches. No exploit/bypass PoCs; no live nftables/iptables mutation.**

## Mental model

SNI allowlist / cipher policy as data.

## Diagram

```text
  Principal / Subject
       │  credentials / assertion
       ▼
  Identity provider ──► token / session
       │
       ▼
  Policy engine (RBAC / ABAC)
       │ allow / deny
       ▼
  Resource
```

## Labs

- `09-01` — SNI allowlist policy data (`lab_09_01_sni_allowlist`)
- `09-02` — Cipher suite policy as data (`lab_09_02_cipher_policy`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized / defensive config only)?

## Standards

- **PRIMARY:** TLS terminate as policy data — no crypto impl
- See also track [REFERENCES.md](../REFERENCES.md)
