# Capstone projects

Host-testable health & monitoring sketches. Each project is a standalone
crate (`cargo test` inside the folder).

| Project | Goal |
|---------|------|
| [probe-orchestrator](./probe-orchestrator/) | Startup → readiness → liveness policy orchestration |
| [health-json-api](./health-json-api/) | Aggregate deps into status/checks[] (no silent omit) |
| [prom-text-encoder](./prom-text-encoder/) | Metric IR → Prometheus text exposition |
| [slo-budget-calc](./slo-budget-calc/) | SLI → SLO compliance → burn → severity |
| [alert-router](./alert-router/) | Expr/`for` fire → severity → pager/ticket |
| [cardinality-guard](./cardinality-guard/) | Label/series caps reject explosion |
