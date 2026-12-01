# Standards & references — unified format logging

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-logging-mindset` | Industry structured logging; fail-closed schemas | Unstructured vs structured |
| `01-log-record-core-fields` | **OpenTelemetry Logs** resource/service; ECS `@timestamp` / `message` concepts | Core contract |
| `02-severity-levels-normalize` | **RFC 5424** severity vocabulary; OTel severity number concepts | Synonym map; reject unknown |
| `03-json-line-encode-lossless` | **JSON RFC 8259**; NDJSON / JSON Lines | Ordered keys; no silent drop |
| `04-ecs-like-field-set` | **Elastic Common Schema (ECS)** field concepts | Catalog vocabulary — not lock-in |
| `05-otel-log-attributes` | **OpenTelemetry Logs Data Model** | Body, attributes, dropped count |
| `06-correlation-trace-span-ids` | **W3C Trace Context**; OTel correlation | trace_id / span_id / request_id |
| `07-context-propagation-baggage` | **W3C Trace Context** (`traceparent`); baggage concepts | Extract/inject → log fields |
| `08-pii-redact-before-emit` | **OWASP Logging Cheat Sheet** (high-level); `security/controls` | Redact before emit |
| `09-sampling-and-rate-limit` | OTel / SRE sampling practice | Per-key + overflow metric |
| `10-multi-sink-routing` | Industry multi-sink logging | Default sink required |
| `11-batch-flush-backpressure` | Bounded buffer / backpressure practice | Explicit drop counter |
| `12-clock-skew-ts-normalize` | Distributed systems clock skew practice | Wall vs mono; future skew |
| `13-schema-version-compat` | Schema evolution / SemVer-compat for log contracts | v1→v2 migrate |
| `14-audit-vs-app-log-split` | Audit logging practice; `security/controls` | Tamper-evident append sketch |
| `15-query-filter-field-index` | Search/index field-presence concepts | Not a SIEM product |
| `16-delivery-log-conformance-gate` | CI quality gates + OWASP logging hygiene | Required + redact gate |

Primary anchors:

- **[OpenTelemetry Logs](https://opentelemetry.io/docs/specs/otel/logs/)** — log data model vocabulary
- **[Elastic Common Schema (ECS)](https://www.elastic.co/guide/en/ecs/current/index.html)** — field naming concepts (not product lock-in)
- **[RFC 5424](https://datatracker.ietf.org/doc/html/rfc5424)** — syslog severity bridge vocabulary
- **[W3C Trace Context](https://www.w3.org/TR/trace-context/)** — `traceparent` propagation
- **[JSON RFC 8259](https://datatracker.ietf.org/doc/html/rfc8259)** — JSON text
- **[OWASP Logging Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html)** — high-level logging hygiene

Companion tracks: `engineering/se-arch` (OTel/SRE), `engineering/llm-ai` (span redact),
`security/controls` (logging/redaction/audit).
