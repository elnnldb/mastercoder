# Hardcore programmer alignment — health check & monitoring

Not “add a /health that always returns 200.” **Own the contracts** —
probe policies, dependency graphs, health JSON honesty, metric IR,
exposition, SLIs/SLOs/budgets, alert routing, cardinality, staleness.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| Liveness/readiness/startup policy sketches | Live kubelet / CRI |
| Dependency fail-any vs critical | Real DB/cache drivers |
| Health JSON status/checks[] | Full HTTP frameworks |
| Counter/gauge/histogram IR + labels | Full client SDKs |
| HELP/TYPE/sample text encode | Guaranteed scrapers |
| SLI ratios + SLO compliance | Multi-window dashboards |
| Burn → severity | Vendor burn-alert products |
| Expr + `for` gate | Live rule evaluators |
| Pager vs ticket routing | PagerDuty/Opsgenie APIs |
| Heartbeat TTL down | Kernel watchdogs |
| Cardinality caps | TSDB admin tooling |
| Staleness factor | Full PromQL stale markers |
| Delivery checklist gate | Org certification suites |

## How the pieces fit

```
00 Mindset ──► 01 Liveness ──► 02 Readiness ──► 03 Startup
        │
        └──── 04 Deps ──► 05 Health JSON ──► 06 Metric IR ──► 07 Prom text
                              │
         08 SLI ──► 09 SLO ──► 10 Burn ──► 11 Alert for ──► 12 Routing
                              │
         13 Heartbeat ──► 14 Cardinality ──► 15 Staleness ──► 16 Delivery
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Probes | 01–03 | Restart vs LB vs grace |
| Deps / payload | 04–05 | Critical policy; no silent omit |
| Metrics | 06–07, 14–15 | Types, exposition, card, stale |
| SRE objectives | 08–10 | SLI → SLO → burn |
| Alerting | 11–13 | for-gate, route, watchdog |
| Delivery | 16 | Conformance AND-gate |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
