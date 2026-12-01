# 04 — Dependency check graph

> **FIDELITY:** In-process dependency graph IR — not live DB/cache/queue clients.

## Mental model

Health aggregates dependency checks; critical vs optional changes fail policy.

## Diagram

```text
      service health
           │
   ┌───────┼────────┐
   ▼       ▼        ▼
  DB     cache    queue
critical optional critical
   │       │        │
   └───────┴────────┘
           │
    fail-any OR fail-critical-only
```

## Labs

- `04-01` — DB/cache/queue check nodes (`lab_04_01_dep_check_nodes`)
- `04-02` — Fail-any vs fail-critical (`lab_04_02_fail_any_vs_critical`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Industry dependency health checks; companion se-arch SRE**
- Full map: [REFERENCES.md](../REFERENCES.md)
