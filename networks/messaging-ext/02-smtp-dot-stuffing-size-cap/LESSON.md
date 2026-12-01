# 02 — SMTP dot-stuffing / size

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Message size / line caps.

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

- `02-01` — Dot stuffing (`lab_02_01_dot_stuffing`)
- `02-02` — Message/line caps (`lab_02_02_message_line_caps`)

```bash
make lab 02-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 5321 DATA / dot-stuffing + defensive size caps
- See also track [REFERENCES.md](../REFERENCES.md)
