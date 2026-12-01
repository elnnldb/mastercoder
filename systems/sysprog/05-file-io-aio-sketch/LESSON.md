# 05 — File I/O / nonblock sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

## Mental model

```
Blocking I/O stalls threads; O_NONBLOCK + poll/select yields readiness.
```

## Rules that matter

1. EAGAIN/EWOULDBLOCK are normal under nonblock.
2. select FD_SETSIZE limits; prefer poll.
3. True AIO/io_uring is Linux-specific — sketch only.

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

- `05-01` — Nonblocking read loop
- `05-02` — poll readiness

```bash
make lab ID=05-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. When do you get EAGAIN?
2. poll vs select?
3. Why not busy-spin?

## Standards

- **PRIMARY:** POSIX.1 I/O; POSIX AIO; Linux io_uring (kernel)
- See also track [REFERENCES.md](../REFERENCES.md)
