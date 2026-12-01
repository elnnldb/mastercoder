# 10 — Matrix client event


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Room event type/body JSON-ish fields.

## Diagram

```text
  local TRS ──► parent ──► … ──► world matrix
  v_world = M_world * v_local
```

## Labs

- `10-01` — Event type/body (`lab_10_01_event_type_body`)
- `10-02` — Room/event ids (`lab_10_02_room_event_ids`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Matrix client-server event sketch
- See also track [REFERENCES.md](../REFERENCES.md)
