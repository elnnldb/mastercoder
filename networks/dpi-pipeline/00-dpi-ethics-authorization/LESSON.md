# 00 — written authorization + scope gate; fail-closed

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Written auth + scope gate; fail-closed without authorization.

## Diagram

```text
  request to inspect ──► written auth present?
              │ no                         │ yes
              ▼                            ▼
         DENY (fail-closed)        scope matches target?
                                         │ no / yes
                                         ▼
                                    DENY / ALLOW
```

## Labs

- `00-01` — Written authorization record gate (`lab_00_01_written_authorization`)
- `00-02` — Scope allowlist + fail-closed (`lab_00_02_scope_gate_fail_closed`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** NIST SP 800-94 — IDS deployment / authorized monitoring concepts (high-level)
- See also track [REFERENCES.md](../REFERENCES.md)
