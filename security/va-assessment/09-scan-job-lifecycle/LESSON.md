# 09 — Scan job lifecycle

**AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.**

Enterprise vulnerability assessment workflows as **host-testable data and gates** —
authorization, inventory, discovery, policy, plugins, findings, CVSS, SLA, jobs,
exports, FP workflow, remediation, compliance map, reports, continuous cadence.
Vendor vocabulary (e.g. scanner repository / export job) is **industry workflow**,
not product lock-in. Synthetic fixtures only.

Scan jobs are state machines: queued → running → completed|failed with gated transitions. Allowing arbitrary jumps (completed → running, or skipping failure) corrupts dashboards and SLA clocks—the lifecycle bug scanners hit when ops retry without a real transition table.

## Mental model

Job lifecycle with valid transitions only.

## Diagram

```text
            ┌─────────┐
            │ queued  │
            └────┬────┘
                 │ start
                 ▼
            ┌─────────┐
       ┌───►│ running │───┐
       │    └────┬────┘   │
       │         │        │
  (illegal)      │ ok     │ error
       │         ▼        ▼
       │   ┌──────────┐ ┌────────┐
       └───│completed │ │ failed │
           └──────────┘ └────────┘

  Valid: queued→running→completed | queued→running→failed
  Reject any other edge (transition gate)
```

## Labs

- `09-01` — queued→running→completed→failed (`lab_09_01_job_states`)
- `09-02` — Valid state transitions (`lab_09_02_transition_gate`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (authorized VA / metadata only)?

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
