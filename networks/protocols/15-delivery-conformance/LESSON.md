# 15 — Delivery conformance

Shipping a protocol stack without a conformance gate and parse-error metrics is how silent framing bugs reach prod. Release only when the checklist is green and error counters prove the parser fails closed under junk — not when “it worked on my laptop.”

## Mental model

**Checklist** = required behaviors (bounds, NEED_MORE, reject illegal). **Metrics** = counters for parse errors / oversize / truncates that ops can alert on.

## Diagram

```text
  CI / release gate                   Runtime
    │                                    │
    │  conformance checklist             │
    │  □ length caps                     │
    │  □ NEED_MORE vs ERROR              │
    │  □ golden + mutate-reject          │
    │  □ FSM illegal transitions         │
    │──────── pass ─────────────────────►│ deploy
    │                                    │
    │                         metrics:   │
    │                         parse_err++│──► page if spike
    │                         oversize++ │

  Fail closed: bad frame → error + metric; never “best effort” accept
```

## Labs

- `15-01` — Conformance checklist (`lab_15_01_conformance_checklist.c`)
- `15-02` — Parse error metrics (`lab_15_02_metric_parse_errors.c`)

```bash
make lab ID=15-01
```

## Common Mistakes

Shipping with unchecked goldens; metrics that only count successes; treating checklist items as docs instead of executable asserts.

## Checkpoint

1. What gates a release for a protocol parser?
2. Which metrics prove parser health under adversarial input?
3. How should parse_error counters behave on oversize vs NEED_MORE?
4. Why is “best effort” accept of corrupt frames a production incident?

## Standards

- **PRIMARY:** Normative protocol RFCs/OASIS specs for the stack under test
- See also track [REFERENCES.md](../REFERENCES.md)
