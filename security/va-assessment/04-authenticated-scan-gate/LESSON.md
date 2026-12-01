# 04 — Authenticated scan gate

**AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.**

## Mental model

Enterprise vulnerability assessment workflows as **host-testable data and gates** —
authorization, inventory, discovery, policy, plugins, findings, CVSS, SLA, jobs,
exports, FP workflow, remediation, compliance map, reports, continuous cadence.
Vendor vocabulary (e.g. scanner repository / export job) is **industry workflow**,
not product lock-in. Synthetic fixtures only.

## Diagram

```text
  app ── request ──► secrets engine / HSM
                         │
                         ▼
                    lease + TTL + secret
                         │
              renew ─────┼───── revoke
                         ▼
                      expire
```

## Labs

- `04-01` — Credential present check (`lab_04_01_cred_present`)
- `04-02` — Cred + scope → auth scan (`lab_04_02_auth_scan_allow`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized VA / metadata only)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
