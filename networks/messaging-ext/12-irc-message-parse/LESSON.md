# 12 — IRC message parse

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

prefix/command/params.

## Diagram

```text
  producer
       │
       ▼
  broker / topic / queue
       │
       ▼
  consumer ack
```

## Labs

- `12-01` — Prefix/command (`lab_12_01_prefix_command`)
- `12-02` — Params/trailing (`lab_12_02_params_trailing`)

```bash
make lab 12-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 1459 / 2812 IRC
- See also track [REFERENCES.md](../REFERENCES.md)
