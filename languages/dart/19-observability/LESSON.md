# 19 — Observability (Zone Correlation + Counters)

Hardcore Dart services bind a **correlation id** in a Zone and expose a tiny
**counter façade** before picking a telemetry vendor.

## Mental model

```
runZoned(zoneValues: {#correlationId: id}) → ambient read
CounterRegistry.inc(name, labels) → monotonic series
```

## Do This

1. Read this lesson; say how Zone values avoid signature threading.
2. Study `19-01` / `19-02` — predict before running.
3. `./scripts/run-lab.sh 19-01` then `19-02` — expect green.
4. **HARD MODE:** wipe bodies; rebuild blind.


## Diagram

```text
Zone / runZonedGuarded
  error zone ──▶ corr id in zone values
  counters · timers · export
```

## Labs

- `19-01` — Zone correlation id
- `19-02` — Counter registry

## Checkpoint

1. Where is the correlation id created vs read?
2. Why sort label keys when building a series name?

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
