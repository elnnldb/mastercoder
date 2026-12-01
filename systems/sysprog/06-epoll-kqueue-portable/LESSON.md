# 06 — Portable reactor

## Mental model

```
Abstract reactor: register FD, wait for events. kqueue on Darwin; poll fallback everywhere.
```

## Rules that matter

1. Never hard-require epoll in portable libs.
2. Level-triggered is safer to start.
3. Edge-triggered needs careful drain loops.

## Diagram

```text
  Reader / Phone                 Tag / SE / Peer
       │                              │
       │  RF / ISO14443 / ATT         │
       │─────────────────────────────►│
       │  APDU / GATT response        │
       │◄─────────────────────────────│
```

## Labs

- `06-01` — Reactor register/wait
- `06-02` — Timer + FD wake

```bash
make lab ID=06-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. kqueue EVFILT_READ meaning?
2. Why poll fallback?
3. LT vs ET?

## Standards

- **PRIMARY:** Linux epoll(7); BSD kqueue; POSIX poll/select
- See also track [REFERENCES.md](../REFERENCES.md)
