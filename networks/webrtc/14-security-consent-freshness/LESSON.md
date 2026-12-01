# 14 — ICE consent freshness

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

ICE consent freshness stops media when consent checks go stale.

## Mental model

ICE consent

## Diagram

```text
  last_consent_ms ──► age = now - last
        │
        ▼
   age > timeout? → STALE (stop send)
        │ else
        ▼
      FRESH
```

## Labs

- `14-01` — Consent timer (`lab_14_01_consent_timer`)
- `14-02` — Freshness gate (`lab_14_02_consent_freshness`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** RFC 7675 ICE consent freshness
- See also track [REFERENCES.md](../REFERENCES.md)
