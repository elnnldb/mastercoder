# 18 — Signals & Graceful Shutdown

Handlers must stay async-signal-safe. Prefer a **self-pipe** (or `signalfd` on
Linux) so the main loop wakes with `poll`/`select` instead of racing on a flag
alone. Thread pools need a drain protocol: stop accepting work, finish in-flight
jobs, then join.


## Diagram

```text
signal (SIGINT/TERM) ──▶ handler (async-signal-safe)
                              │
                         set flag / write pipe
main loop ──▶ see flag ──▶ drain ──▶ cleanup ──▶ exit
```

## Labs

- `18-01` — SIGTERM/SIGINT via self-pipe (+ flag)
- `18-02` — Thread-pool graceful drain

## Checkpoint

1. Why is `printf` illegal inside a signal handler?
2. What does the self-pipe buy you over a bare `sig_atomic_t` flag?
3. When is a pool “drained” vs merely “signaled to stop”?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
