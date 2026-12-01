# Unified format logging — hardcore **structured / correlated / redacted logs** (Rust)

Become expert at **unified format logging** in Rust: unstructured vs structured
mindset, fail-closed schemas, core log fields, severity normalize, lossless
JSON-line encode, ECS-like field catalogs, OTel log body/attributes with explicit
dropped counts, trace/span/request correlation, W3C-like context propagation,
PII/secret redaction before emit, per-key sampling + overflow metrics, multi-sink
routing with required default, batch flush backpressure with drop counters,
clock-skew timestamp gates, schema v1→v2 migration, audit vs app split with
tamper-evident append sketches, field-presence indexes, and delivery conformance
gates — all **host-testable** (`cargo test --workspace --lib`).

> Not a SIEM product track. Industry schemas (ECS concepts, OTel Logs, RFC 5424
> severity, W3C Trace Context) are **vocabulary** — labs are teaching sketches.

Companion: [`../se-arch/`](../se-arch/) (OTel/SRE), [`../llm-ai/`](../llm-ai/)
(span redact), [`../../security/controls/`](../../security/controls/).

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/engineering/unified-logging
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Logging mindset](./00-logging-mindset/) | Unstructured vs structured; fail-closed |
| 01 | [Core fields](./01-log-record-core-fields/) | ts, level, msg, service, env |
| 02 | [Severity normalize](./02-severity-levels-normalize/) | Trace→fatal; reject unknown |
| 03 | [JSON line encode](./03-json-line-encode-lossless/) | Ordered keys; no silent drop |
| 04 | [ECS-like fields](./04-ecs-like-field-set/) | Catalog + strict validate |
| 05 | [OTel attributes](./05-otel-log-attributes/) | Body + attrs; dropped count |
| 06 | [Correlation ids](./06-correlation-trace-span-ids/) | trace/span/request bind |
| 07 | [Propagation](./07-context-propagation-baggage/) | Extract/inject → log fields |
| 08 | [PII redact](./08-pii-redact-before-emit/) | Patterns; never log secrets |
| 09 | [Sampling](./09-sampling-and-rate-limit/) | Per-key sample; overflow metric |
| 10 | [Multi-sink](./10-multi-sink-routing/) | Route; default required |
| 11 | [Backpressure](./11-batch-flush-backpressure/) | Queue cap; drop counter |
| 12 | [Clock skew](./12-clock-skew-ts-normalize/) | Mono vs wall; future skew |
| 13 | [Schema compat](./13-schema-version-compat/) | v1→v2 migrate; reject unknown |
| 14 | [Audit split](./14-audit-vs-app-log-split/) | Channels + hash-chain sketch |
| 15 | [Field index](./15-query-filter-field-index/) | Presence index + filter |
| 16 | [Delivery gate](./16-delivery-log-conformance-gate/) | Required + redact release gate |

## Capstones

See [`projects/`](./projects/).

## Rules

- Rust only; host-testable sketches — no vendor SIEM lock-in.
- Complete reference labs — blank & rebuild yourself (LTHW).
- Fail closed: reject unknown severity/schema; no silent drop without metric.
- Redact before emit; never teach secret exfiltration.
