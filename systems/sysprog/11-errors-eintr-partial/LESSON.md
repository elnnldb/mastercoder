# 11 — EINTR & partial I/O

## Mental model

```
Syscalls can return EINTR or transfer fewer bytes than requested.
```

## Rules that matter

1. Loop on EINTR unless you intended interruption.
2. write_full / read_full helpers.
3. Distinguish short I/O from EOF.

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

- `11-01` — read_full / write_full
- `11-02` — EINTR restart

```bash
make lab ID=11-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. When is short write OK?
2. SA_RESTART vs manual loop?
3. EOF vs EAGAIN?

## Standards

- **PRIMARY:** POSIX.1 error and partial I/O semantics
- See also track [REFERENCES.md](../REFERENCES.md)
