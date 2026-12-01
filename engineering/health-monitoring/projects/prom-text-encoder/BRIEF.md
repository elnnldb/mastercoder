# prom-text-encoder

## Goal

Metric IR → Prometheus text exposition

## Run

```bash
cd projects/prom-text-encoder
cargo test
```

## Acceptance

- [x] HELP/TYPE/sample lines
- [x] Counter/gauge families
- [x] Labeled samples
- [x] FIDELITY: sketch encoder

## Depends

Modules 06, 07.
