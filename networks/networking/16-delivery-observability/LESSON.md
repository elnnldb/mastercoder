# 16 — Delivery observability

Without counters and correlation IDs, packet loss is folklore — on-call cannot tell ACL drops from OOM drops, and logs across hops never stitch into one story.

## Mental model

- Counters: `rx`, `tx`, `drop_acl`, `drop_oom` — increment on the event path.
- Span IDs: fixed-width hex so logs/traces join across services.
- Syslog/OTel are the delivery plane for *signals*, not for payloads.

## Diagram

```text
  packet path:
    on_rx++ ──► policy?
                 ├─ deny  → drop_acl++
                 ├─ oom   → drop_oom++
                 └─ ok    → on_tx++

  correlation:
  span 0xdeadbeefcafebabe  ↔  "deadbeefcafebabe"
         │
         ▼
  logs / traces share the same 16-hex id
```

## Labs

- `lab_16_01_metric_counters.c` — increment rx/tx/drop reason counters
- `lab_16_02_trace_span_id.c` — format and parse 16-hex span IDs

```bash
make lab ID=16-01
```

## Explanation

- Prefer reason-tagged drops over a single `drop` blob.
- Span hex must round-trip; reject non-hex early.
- Wire metrics to alerts on rates/ratios, not only absolute totals.

## Common Mistakes

- Counters updated off-path (race / missed events).
- Variable-length IDs that break log parsers.
- High-cardinality labels that explode metric backends.

## Checkpoint

1. Which counters matter for delivery triage, and why by reason?
2. Why carry span IDs across hops?
3. What width/format does the span lab use?
4. How do counters relate to syslog/OTel in production?
5. What goes wrong if drops are uncounted but retries keep firing?

## Standards

- **PRIMARY:** RFC 5424 (syslog); OpenTelemetry (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
