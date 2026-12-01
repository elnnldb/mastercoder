# 03 — Unix sockets

## Mental model

```
AF_UNIX connects processes on one host via pathname (or abstract on Linux).
```

## Rules that matter

1. unlink leftover socket paths.
2. SOCK_STREAM = reliable bytes; framing is your job.
3. credentials can be passed (SCM_CREDENTIALS) — advanced.

## Diagram

```text
  user request
       │
       ▼
  syscall
       │
       ▼
  kernel resource
```

## Labs

- `03-01` — AF_UNIX echo
- `03-02` — Pathname socket hygiene

```bash
make lab ID=03-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why unlink before bind?
2. Stream vs datagram?
3. macOS abstract sockets?

## Standards

- **PRIMARY:** POSIX.1 / BSD AF_UNIX sockets
- See also track [REFERENCES.md](../REFERENCES.md)
