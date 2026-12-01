# Health check & monitoring — hardcore **standard ops signals** (Rust)

Become expert at **vendor-neutral health checks and monitoring** in Rust:
health ≠ metrics ≠ logs mindset, golden signals, liveness/readiness/startup
probe contracts, dependency check graphs (fail-any vs fail-critical), health
JSON payloads (no silent omit), Prometheus-style metric IR + text exposition,
SLI/SLO/error-budget burn, alert expr/`for` gates, severity routing
(pager vs ticket), heartbeat watchdogs, cardinality caps, scrape staleness,
and delivery monitoring conformance — all **host-testable**
(`cargo test --workspace --lib`).

> **FIDELITY:** Labs are teaching sketches / host façades — synthetic fixtures;
> **not** wire-compatible with production Prometheus, Kubernetes, or paging
> products unless a lab explicitly says otherwise.

## Companions

- `systems/containers-k8s` — probe mechanics
- `engineering/se-arch` — SRE / observability sketch
- `networks/api-gateway` — gateway health
- `engineering/unified-logging` — sibling logging track

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/engineering/health-monitoring
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Health monitoring mindset](./00-health-monitoring-mindset/) | Health ≠ metrics ≠ logs; golden signals |
| 01 | [Liveness probe contract](./01-liveness-probe-contract/) | Fail → restart policy gate |
| 02 | [Readiness probe contract](./02-readiness-probe-contract/) | Fail → remove from LB |
| 03 | [Startup probe window](./03-startup-probe-window/) | Slow start grace |
| 04 | [Dependency check graph](./04-dependency-check-graph/) | DB/cache/queue; fail-any vs critical |
| 05 | [Health JSON payload](./05-health-json-payload/) | status/checks[]; no silent omit |
| 06 | [Metrics IR](./06-metrics-counter-gauge-histogram/) | Counter/gauge/histogram + labels |
| 07 | [Prometheus text exposition](./07-prometheus-text-exposition-sketch/) | HELP/TYPE/samples encode |
| 08 | [SLI definition](./08-sli-definition/) | Availability/latency ratios |
| 09 | [SLO objective window](./09-slo-objective-window/) | Target + compliance |
| 10 | [Error budget burn](./10-error-budget-burn/) | Burn rate → severity |
| 11 | [Alert rule threshold](./11-alert-rule-threshold/) | Expr + for duration |
| 12 | [Alert routing severity](./12-alert-routing-severity/) | Pager vs ticket |
| 13 | [Heartbeat watchdog](./13-heartbeat-watchdog/) | Missed beat → down |
| 14 | [Cardinality label cap](./14-cardinality-label-cap/) | Reject series explosion |
| 15 | [Scrape interval staleness](./15-scrape-interval-staleness/) | Stale metric detection |
| 16 | [Delivery conformance](./16-delivery-monitoring-conformance/) | Probes + metrics + SLO gate |

## Capstones

See [`projects/`](./projects/).

## Rules

- Rust only; host-testable sketches — fixtures/mocks.
- Complete reference labs — blank & rebuild yourself (LTHW).
- Vendor-neutral vocabulary (Kubernetes probes, Prometheus, SRE workbook) — not product lock-in.
- FIDELITY: teaching façades, not production wire compatibility.
