# Hardcore programmer alignment — unified format logging

Not “paste JSON into a vendor dashboard.” **Own the log contract** — schema,
severity, encode, correlation, redaction, sampling, routing, backpressure,
clock skew, migration, audit integrity, and release gates.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| Structured vs unstructured; fail-closed schema | Full logging frameworks (tracing/log4rs) |
| Core fields + required gate | Vendor schema registries |
| Severity synonym map; reject unknown | Full RFC 5424 wire syslog |
| Ordered JSON-line encode (minimal) | serde_json / full RFC 8259 edge cases |
| ECS-*like* catalog validate | Elastic stack / full ECS versions |
| OTel body + attrs + dropped count | OTLP exporters / collectors |
| trace/span/request bind | Live distributed tracers |
| W3C-like traceparent extract/inject | Full baggage / multi-header meshes |
| PII/secret redact before emit | Full DLP / ML classifiers |
| Per-key sample + overflow metric | Adaptive tail sampling platforms |
| Multi-sink route + default required | Fluent Bit / Vector / vendor shippers |
| Queue cap + drop counter | Disk spool / WAL shippers |
| Wall vs mono; future skew reject | NTP / TrueTime services |
| v1→v2 field migrate | Full schema registry products |
| Audit vs app + toy hash chain | WORM storage / HSM signing |
| Field presence index | Search engines / SIEM indexes |
| Required + redact release gate | Full observability CI platforms |

## How the pieces fit

```
00 Mindset ──► 01 Core ──► 02 Severity ──► 03 JSON line ──► 04 ECS-like
        │
        └──── 05 OTel attrs ──► 06 Correlation ──► 07 Propagation ──► 08 Redact
                              │
         09 Sample ──► 10 Route ──► 11 Backpressure ──► 12 Clock ──► 13 Migrate
                              │
         14 Audit split ──► 15 Field index ──► 16 Delivery gate
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Schema / encode | 00–04 | Fail closed; lossless required fields |
| OTel / correlate | 05–07 | Dropped counts + id binding |
| Safety | 08, 16 | Redact before emit; release gate |
| Ops | 09–12 | Sample metrics, route, backpressure, skew |
| Evolve / audit | 13–15 | Migrate, chain, index |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
