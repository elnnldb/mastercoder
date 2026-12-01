# 00 — Messaging-ext mindset

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Email vs broker vs social vs push vs financial.

## Diagram

```text
  producer
       │
       ▼
  protocol gateway
       │
       ▼
  consumer
```

## Labs

- `00-01` — Family classify (`lab_00_01_family_classify`)
- `00-02` — Concern ownership (`lab_00_02_concern_ownership`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Email / broker / social / push / financial messaging placement
- See also track [REFERENCES.md](../REFERENCES.md)
