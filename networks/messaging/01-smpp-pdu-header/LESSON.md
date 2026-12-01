# 01 — SMPP PDU header

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

SMPP sessions bind, submit messages, and receive delivery receipts (DLRs) as length-prefixed PDUs. Misreading `command_length` / `sequence_number` desyncs the stream; real SMS gateways then drop binds or mis-correlate DLRs under load.

## Mental model

command_length / command_id / command_status / sequence_number.

## Diagram

```text
  ESME                              SMSC
    │                                 │
    │  bind_transmitter / receiver    │
    │────────────────────────────────►│
    │  bind_resp (status=OK)          │
    │◄────────────────────────────────│
    │                                 │
    │  submit_sm (seq=N)              │
    │────────────────────────────────►│
    │  submit_sm_resp (message_id)    │
    │◄────────────────────────────────│
    │                                 │
    │  deliver_sm (DLR, seq=M)        │
    │◄────────────────────────────────│
    │  deliver_sm_resp                │
    │────────────────────────────────►│

  PDU header: | length | command_id | status | sequence |
```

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
