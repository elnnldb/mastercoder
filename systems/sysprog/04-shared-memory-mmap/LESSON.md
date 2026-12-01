# 04 — Shared memory / mmap

## Mental model

```
mmap maps pages; MAP_SHARED + fork shares mutations; file-backed persists.
```

## Rules that matter

1. munmap when done; close FD after map if not needed.
2. Alignment and page size matter for offsets.
3. Race without sync — shared memory is not a queue.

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

- `04-01` — Anonymous shared mmap
- `04-02` — File-backed mmap

```bash
make lab ID=04-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. MAP_PRIVATE vs SHARED after fork?
2. Who sees stores?
3. Why msync?

## Standards

- **PRIMARY:** POSIX.1 mmap / shared memory
- See also track [REFERENCES.md](../REFERENCES.md)
