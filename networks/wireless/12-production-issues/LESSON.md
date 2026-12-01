# 12 — Production issues

Retries and bounded queue drops under radio load.

## Diagram

```text
  authorized scope
       │
       ▼
  discover → test → evidence
       │
       ▼
  finding (severity / CVSS sketch) → retest
```

## Labs

- `12-01` — Scan retry
- `12-02` — Queue drop

```bash
make lab ID=12-01
```

## Checkpoint

1. When to stop retrying?
2. Drop-oldest vs reject-new?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (field RF / stack failures)
- See also track [REFERENCES.md](../REFERENCES.md)
