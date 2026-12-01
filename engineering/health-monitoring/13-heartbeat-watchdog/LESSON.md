# 13 — Heartbeat watchdog

> **FIDELITY:** Logical clock heartbeat — not a kernel watchdog device.

## Mental model

If the last beat is older than TTL, declare the component down.

## Diagram

```text
component ──beat──► watchdog.last = now
                         │
                    tick (now)
                         │
                now - last > ttl?
                         │ yes
                         ▼
                       DOWN
```

## Labs

- `13-01` — Heartbeat record (`lab_13_01_heartbeat_record`)
- `13-02` — Missed beat → down (`lab_13_02_missed_beat_down`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. What fails in production if you skip this contract?
3. How does this relate to companion tracks (k8s probes / SRE / gateway / logging)?

## Standards

- **PRIMARY: Industry heartbeat / deadman's switch practice**
- Full map: [REFERENCES.md](../REFERENCES.md)
