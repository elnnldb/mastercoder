# 01 — SMPP PDU header

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

command_length / command_id / command_status / sequence_number.

## Labs

- `01-01` — Parse PDU header (`lab_01_01_parse_pdu_header`)
- `01-02` — Encode PDU header (`lab_01_02_encode_pdu_header`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** SMPP 3.4 / 5.0 PDU header
- See also track [REFERENCES.md](../REFERENCES.md)
