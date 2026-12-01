# 09 — Simulcast RID sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

Simulcast layers are identified by RID; receivers select a preferred layer.

## Mental model

RID layer select

## Diagram

```text
  layers: rid=low|mid|high
        │
        ▼
   preferred list
        │
        ▼
   select first available
```

## Labs

- `09-01` — RID parse (`lab_09_01_rid_parse`)
- `09-02` — Layer select (`lab_09_02_layer_select`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** WebRTC simulcast / RID practice
- See also track [REFERENCES.md](../REFERENCES.md)
