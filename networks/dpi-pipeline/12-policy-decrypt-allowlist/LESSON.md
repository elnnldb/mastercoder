# 12 — SNI/dest → decrypt permitted? (policy gate)

**AUTHORIZED LAB / NETWORK DEFENSE ONLY — no unauthorized sniffing, no TLS MITM attack kits, no malware C2 weaponization.**

## Mental model

Policy decrypt allowlist: SNI and destination must both permit.

## Diagram

```text
  SNI + dest_ip
       │
       ├─ SNI ∈ allowlist?
       └─ dest ∈ allowlist?
              │ both yes → DecryptPermitted
              └─ else → DenyDecrypt (fail-closed)
```

## Labs

- `12-01` — SNI decrypt allowlist (`lab_12_01_sni_decrypt_allow`)
- `12-02` — Dest + SNI combined gate (`lab_12_02_dest_decrypt_gate`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized network defense / lab only)?

## Standards

- **PRIMARY:** TLS terminate *policy* / decrypt allowlist (authorized destinations)
- See also track [REFERENCES.md](../REFERENCES.md)
