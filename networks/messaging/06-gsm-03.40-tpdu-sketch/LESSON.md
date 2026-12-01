# 06 — GSM 03.40 TPDU sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

SMS-SUBMIT TPDU field sketch (3GPP TS 23.040 / GSM 03.40).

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

- `06-01` — SMS-SUBMIT fields (`lab_06_01_sms_submit_fields`)
- `06-02` — TP-UD length / DCS (`lab_06_02_tp_ud_dcs`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** GSM 03.40 / 3GPP TS 23.040 SMS-SUBMIT
- See also track [REFERENCES.md](../REFERENCES.md)
