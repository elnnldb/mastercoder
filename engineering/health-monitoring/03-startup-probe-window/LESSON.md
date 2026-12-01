# 03 — Startup probe window

> **FIDELITY:** Sketch of startupProbe grace — not a real kubelet probe scheduler.

## Mental model

Startup probe holds off liveness until the process finishes slow boot.

## Diagram

```text
container start
     │
     ▼
┌─ startupProbe window ─┐
│  fail OK within grace │
│  success → handoff    │
└──────────┬────────────┘
           ▼
    liveness + readiness armed
```

## Labs

- `03-01` — Slow start grace window (`lab_03_01_slow_start_grace`)
- `03-02` — Startup then handoff to liveness (`lab_03_02_handoff_to_liveness`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Kubernetes startupProbe**
- Full map: [REFERENCES.md](../REFERENCES.md)
