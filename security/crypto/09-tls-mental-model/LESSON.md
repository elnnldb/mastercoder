# 09 — TLS handshake mental model

## Mental model

```
State machine + transcript; do not invent TLS.
```

## Rules that matter

1. Transition table intuition for debugging.
2. Use rustls / OS TLS — never roll your own handshake.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  Client                         Server
    │  ClientHello                  │
    │──────────────────────────────►│
    │  ServerHello + Cert + Done │
    │◄──────────────────────────────│
    │  Finished / app keys          │
    │◄─────────────────────────────►│
```

## Labs

- `09-01` / `09-02` — see `src/lab_*.rs`

```bash
make lab 09-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: RFC 8446 (TLS 1.3)
- Full map: [REFERENCES.md](../REFERENCES.md)
