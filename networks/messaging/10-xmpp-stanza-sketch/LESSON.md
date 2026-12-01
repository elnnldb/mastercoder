# 10 — XMPP stanza sketch

Host-testable messaging **core** (authorized lab / interop only). Specs are industry references.

## Mental model

message / presence / iq stanza classify + attrs.

## Labs

- `10-01` — Stanza kind classify (`lab_10_01_stanza_kind`)
- `10-02` — Stanza attrs (`lab_10_02_stanza_attrs`)

```bash
make lab 10-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 6120 / RFC 6121 XMPP stanzas
- See also track [REFERENCES.md](../REFERENCES.md)
