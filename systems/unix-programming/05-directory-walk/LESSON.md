# 05 — Directory walk

## Mental model

opendir/readdir iterate directory entries; skip . and ..; cap path depth.

## Diagram

```text
DIR* ──readdir──► dent → name
  skip "." ".." ; depth ≤ MAX
```

## Labs

- `05-01` / `05-02` — filled LTHW references (green on host)

```bash
make lab ID=05-01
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

- **PRIMARY:** POSIX.1 opendir/readdir
- See also track [REFERENCES.md](../REFERENCES.md)
