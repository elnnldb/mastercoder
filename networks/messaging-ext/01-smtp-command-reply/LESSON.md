# 01 — SMTP command/reply

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

EHLO/MAIL/RCPT/DATA reply codes.

## Diagram

```text
  Client                              MTA
  │                                   │
  │  EHLO / MAIL / RCPT
  │──────────────────────────►│
  │                                   │
  │  DATA … <CRLF>.<CRLF>
  │──────────────────────────►│
  │                                   │
  │  2xx / 5xx
  │◄──────────────────────────│
  │                                   │
```

## Labs

- `01-01` — Reply code parse (`lab_01_01_reply_code_parse`)
- `01-02` — Session command order (`lab_01_02_session_command_order`)

```bash
make lab 01-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 5321 SMTP command/reply
- See also track [REFERENCES.md](../REFERENCES.md)
