# 04 — SMPP deliver_sm DLR

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Delivery receipt (DLR) fields in deliver_sm.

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

- `04-01` — DLR fields (`lab_04_01_dlr_fields`)
- `04-02` — Receipt message parse (`lab_04_02_receipt_message_parse`)

```bash
make lab 04-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** SMPP 3.4 / 5.0 deliver_sm / DLR
- See also track [REFERENCES.md](../REFERENCES.md)
