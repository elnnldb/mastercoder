# 12 — Alert routing by severity

> **FIDELITY:** Routing table sketch — not PagerDuty/Opsgenie integration.

## Mental model

Critical pages a human now; warning opens a ticket for daytime work.

## Diagram

```text
alert.severity
     │
     ├─ Critical → Pager (on-call)
     ├─ Warning  → Ticket (queue)
     └─ Info     → Log / digest
```

## Labs

- `12-01` — Severity enum (`lab_12_01_severity_enum`)
- `12-02` — Pager vs ticket route (`lab_12_02_pager_vs_ticket`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: SRE on-call practice; industry alert routing**
- Full map: [REFERENCES.md](../REFERENCES.md)
