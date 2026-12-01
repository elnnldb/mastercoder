# Standards & references — health check & monitoring

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-health-monitoring-mindset` | Google SRE workbook (golden signals); OpenTelemetry metrics concepts | Health ≠ metrics ≠ logs |
| `01-liveness-probe-contract` | **Kubernetes probes** (liveness) | Fail → restart |
| `02-readiness-probe-contract` | **Kubernetes probes** (readiness) | Fail → remove from LB |
| `03-startup-probe-window` | **Kubernetes startupProbe** | Slow start grace |
| `04-dependency-check-graph` | Industry dependency health checks | Fail-any vs critical |
| `05-health-json-payload` | **RFC 7231** HTTP status practice; industry health JSON | No silent omit |
| `06-metrics-counter-gauge-histogram` | **Prometheus / OpenMetrics** types; OTel metrics concepts | IR + labels |
| `07-prometheus-text-exposition-sketch` | **Prometheus exposition format**; OpenMetrics | HELP/TYPE/samples |
| `08-sli-definition` | **Google SRE workbook** (SLI) | Ratios from counters |
| `09-slo-objective-window` | **Google SRE workbook** (SLO) | Target + compliance |
| `10-error-budget-burn` | **Google SRE workbook** (error budgets) | Burn → severity |
| `11-alert-rule-threshold` | Prometheus alerting rules | Expr + for |
| `12-alert-routing-severity` | SRE on-call / routing practice | Pager vs ticket |
| `13-heartbeat-watchdog` | Industry heartbeat / deadman | Missed beat → down |
| `14-cardinality-label-cap` | Prometheus cardinality hygiene | Reject explosion |
| `15-scrape-interval-staleness` | Prometheus scrape / staleness | Stale detection |
| `16-delivery-monitoring-conformance` | SRE delivery readiness | Checklist gate |

Primary anchors:

- **[Kubernetes probes](https://kubernetes.io/docs/tasks/configure-pod-container/configure-liveness-readiness-startup-probes/)** — liveness / readiness / startup vocabulary
- **[Prometheus exposition format](https://prometheus.io/docs/instrumenting/exposition_formats/)** — text format HELP/TYPE/samples
- **[OpenMetrics](https://openmetrics.io/)** — metric type vocabulary
- **[Google SRE workbook](https://sre.google/workbook/table-of-contents/)** — SLI / SLO / error budget (industry)
- **[OpenTelemetry metrics](https://opentelemetry.io/docs/concepts/signals/metrics/)** — metrics concepts
- **[RFC 7231](https://datatracker.ietf.org/doc/html/rfc7231)** — HTTP semantics (status practice for health)

Companions: `systems/containers-k8s`, `engineering/se-arch`, `networks/api-gateway`, `engineering/unified-logging`.
