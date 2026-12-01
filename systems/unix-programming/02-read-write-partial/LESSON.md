# 02 — Partial read / write

## Mental model

read/write may transfer fewer bytes than requested. Loop until done or error.

## Diagram

```text
want N
  read → k (0<k≤N) → continue
  read → 0 → EOF
  read → -1 EINTR → retry
```

## Labs

- `02-01` / `02-02` — filled LTHW references (green on host)

```bash
make lab ID=02-01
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

- **PRIMARY:** POSIX.1 read/write; APUE partial I/O
- See also track [REFERENCES.md](../REFERENCES.md)
