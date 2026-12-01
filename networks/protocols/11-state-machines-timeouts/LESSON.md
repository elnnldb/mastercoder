# 11 — State machines / timeouts

Idle connections and unbounded retries are how half-open sockets and thundering herds eat fleets. Every wait state needs a deadline; every retry path needs a budget — SIP-style timers are the industry pattern, not an afterthought.

## Mental model

Connection FSM (INIT/OPEN/…) plus an **idle timeout** and a **retry budget**. Timeouts fire on silence; budgets stop infinite reconnect loops.

## Diagram

```text
  Peer                                Local stack
    │                                    │
    │  open / data / close events        │
    │◄──────────────────────────────────►│
    │         (silence)                  │
    │                         idle timer │──► CLOSE / ERROR

  FSM:
    INIT ──open──► OPEN ──close──► CLOSING ──► CLOSED
                     │
                     └── on_idle_timeout → CLOSED (or ERROR)

  Retry budget:
    attempts_left = N
    each failure: attempts_left-- ; if 0 → give up (no storm)
```

## Labs

- `11-01` — Connection FSM (`lab_11_01_conn_state_machine.c`)
- `11-02` — Idle timeout budget (`lab_11_02_idle_timeout_budget.c`)

```bash
make lab ID=11-01
```

## Common Mistakes

Resetting idle timers on the wrong events; retrying forever with no jitter/budget; allowing transitions after CLOSED.

## Checkpoint

1. When does an idle timeout fire relative to last useful traffic?
2. Why budget retries instead of unbounded reconnect?
3. Which FSM states must reject further I/O?
4. What should happen if open is attempted from CLOSING?

## Standards

- **PRIMARY:** Industry practice; SIP timers RFC 3261 when relevant
- See also track [REFERENCES.md](../REFERENCES.md)
