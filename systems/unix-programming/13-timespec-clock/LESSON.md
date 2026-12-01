# 13 — Timespec & clocks

## Mental model

clock_gettime and struct timespec give monotonic/realtime; avoid wrapping ints.

## Diagram

```text
CLOCK_MONOTONIC → intervals
CLOCK_REALTIME → wall clock (can jump)
```

## Labs

- `13-01` / `13-02` — filled LTHW references (green on host)

```bash
make lab ID=13-01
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

- **PRIMARY:** POSIX.1 clock_gettime; timespec
- See also track [REFERENCES.md](../REFERENCES.md)
