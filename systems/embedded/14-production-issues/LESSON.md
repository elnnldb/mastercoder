# 14 — Production issues

Field buses fail partially. Queues fill. Systems must degrade, not deadlock.
A retry loop without backoff hammers a dying sensor forever; an unbounded queue
OOMs the MCU under a logging storm — both look like “intermittent” customer
failures that never reproduce on the bench.

## Mental model

Expect partial writes, NACKs, EMI-induced framing, and burst overload.
Bound work: retries, queue depth, and degrade modes (drop lowest priority first).
Fail closed on safety paths; fail soft on telemetry when capacity trips.

## Diagram

```text
  Bus op with bounded retry
  try → fail? → backoff → retry (≤N) → give up + error to caller
                         │
                         └── never spin forever in prod paths

  Bounded queue degrade
  producers → [q depth D] → consumer
                 │ full?
                 ├── drop oldest / lowest prio  (policy)
                 └── signal BACKPRESSURE / DEGRADED

  Priority under stress:
    keep: control / safety frames
    shed: debug logs, nice-to-have metrics
```

## Labs

- `14-01` — Partial write / retry on bus (`lab_14_01_bus_retry.c`)
- `14-02` — Bounded queues + graceful degrade (`lab_14_02_bounded_queue_degrade.c`)

```bash
make lab ID=14-01
```

## Checkpoint

1. Why must retries be bounded and backed off in production firmware?
2. What should happen when a fixed-size queue is full under burst load?
3. Which traffic should you shed first when degrading capacity?
4. How do partial bus writes differ from clean success/fail APIs?
5. Why do bench setups often miss EMI/partial-failure modes?

## Standards

- **PRIMARY:** Industry practice (embedded field failures)
- See also track [REFERENCES.md](../REFERENCES.md)
