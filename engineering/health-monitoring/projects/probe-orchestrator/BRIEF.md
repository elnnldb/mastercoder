# probe-orchestrator

## Goal

Startup → readiness → liveness policy orchestration

## Run

```bash
cd projects/probe-orchestrator
cargo test
```

Host-only fixtures — not a live kubelet.

## Acceptance

- [x] Tests with `cargo test`
- [x] Startup grace defers liveness
- [x] Readiness excludes from LB without restart
- [x] Liveness past threshold requests restart
- [x] FIDELITY: teaching sketch

## Depends

Modules 01, 02, 03.
