# 02 — SMPP bind transmitter

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

bind_transmitter C-octet fields for ESME bind.

## Diagram

```text
  ESME                                SMSC
  │                                   │
  │  bind_* / submit_sm / enquire_link
  │──────────────────────────►│
  │                                   │
  │  *_resp (status, message_id)
  │◄──────────────────────────│
  │                                   │
```

## Labs

- `02-01` — Bind transmitter fields (`lab_02_01_bind_transmitter_fields`)
- `02-02` — Bind response system_id (`lab_02_02_bind_resp_system_id`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** SMPP 3.4 / 5.0 bind_transmitter
- See also track [REFERENCES.md](../REFERENCES.md)
