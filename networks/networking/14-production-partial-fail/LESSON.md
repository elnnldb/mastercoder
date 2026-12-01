# 14 — Production partial fail

Sockets return partial reads and flaky peers retry forever — without reassembly and a retry budget you either corrupt framing or amplify outages into retry storms.

## Mental model

- Assemble chunks until `have == need`; short → wait; overshoot → error.
- Retry budget: capped attempts; exhausted → fail closed.
- TCP delivers a byte stream, not message boundaries (RFC 9293 mindset).

## Diagram

```text
  need=5
  feed "ab"   → have=2  → NEED MORE (0)
  feed "cde"  → have=5  → COMPLETE (1)
  feed extra  → OVERSHOOT → ERROR

  Retry budget max=3:
  fail → fail → ok     ✓
  fail → fail → (4th)  ✗ budget exhausted
```

## Labs

- `lab_14_01_partial_read.c` — append chunks until complete
- `lab_14_02_retry_budget.c` — allow N attempts then hard-fail

```bash
make lab ID=14-01
```

## Explanation

- Never treat one `read()` as one protocol message.
- Bound retries with jitter/backoff in real systems; here the lesson is the cap.
- Oversize feeds are bugs — don’t silently truncate.

## Common Mistakes

- Assuming message-oriented UDP semantics on TCP.
- Infinite retries on non-idempotent calls.
- Ignoring `have > need` as a protocol error.

## Checkpoint

1. How do you fix partial reads for a fixed-length frame?
2. Why does a retry budget matter in prod?
3. What return meaning fits “need more” vs “complete” vs “error”?
4. What happens after `attempts >= max`?
5. Why is TCP message framing an application concern?

## Standards

- **PRIMARY:** Industry practice; TCP concepts in RFC 9293
- See also track [REFERENCES.md](../REFERENCES.md)
