# 00 — Unix programming mindset

## Mental model

Everything is a file descriptor into a kernel object. Process = address space + FD table + credentials.

## Diagram

```text
process
  ├─ FD table ──► open file description ──► inode/pipe/socket
  └─ credentials (uid/gid/umask)
```

## Labs

- `00-01` / `00-02` — filled LTHW references (green on host)

```bash
make lab ID=00-01
```

## Common Mistakes

Ignoring short reads/writes; use-after-close; following symlinks unintentionally; assuming advisory locks are mandatory; wall-clock for intervals.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile input?
3. How does it connect to the next module?
4. Which POSIX call is load-bearing in production?

## Production depth

Named failure modes, FD/ownership discipline, and assertable gates before ship.

## Standards

- **PRIMARY:** POSIX.1-2017; Stevens APUE concepts
- See also track [REFERENCES.md](../REFERENCES.md)
