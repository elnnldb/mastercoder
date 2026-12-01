# 03 — SMPP submit_sm

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

destination_addr and short_message body sketch.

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

- `03-01` — Destination + short_message (`lab_03_01_dest_short_message`)
- `03-02` — Encode submit_sm body (`lab_03_02_encode_submit_sm_body`)

```bash
make lab 03-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** SMPP 3.4 / 5.0 submit_sm
- See also track [REFERENCES.md](../REFERENCES.md)
