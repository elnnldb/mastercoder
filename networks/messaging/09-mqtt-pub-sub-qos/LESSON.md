# 09 — MQTT pub/sub QoS

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

QoS 0 fire-and-forget vs QoS 1 PUBACK gate.

## Diagram

```text
  Publisher ── PUBLISH ──► Broker ── PUBLISH ──► Subscriber
                   │ retain / QoS 0|1|2
```

## Labs

- `09-01` — QoS 0 fire-and-forget (`lab_09_01_qos0_fire_forget`)
- `09-02` — QoS 1 PUBACK gate (`lab_09_02_qos1_puback_gate`)

```bash
make lab 09-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** MQTT OASIS QoS 0/1
- See also track [REFERENCES.md](../REFERENCES.md)
