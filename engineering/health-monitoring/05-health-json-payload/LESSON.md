# 05 — Health JSON payload

> **FIDELITY:** JSON-shaped IR string sketch — not a full HTTP framework response.

## Mental model

Health body exposes status + every check; failed checks must appear.

## Diagram

```text
HealthDocument {
  status: "up" | "down" | "degraded"
  checks: [
    { name, status, detail? }
    ...
  ]
}
rule: failed check MUST remain in checks[]
```

## Labs

- `05-01` — status + checks[] schema (`lab_05_01_status_checks_schema`)
- `05-02` — No silent omit of failed check (`lab_05_02_no_silent_omit_failed`)

```bash
make lab 05-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: RFC 7231 HTTP status practice; industry health JSON schemas**
- Full map: [REFERENCES.md](../REFERENCES.md)
