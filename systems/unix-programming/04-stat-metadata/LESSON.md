# 04 — stat metadata

## Mental model

stat/fstat/lstat fill struct stat: mode, size, times. S_IS* macros classify type.

## Diagram

```text
pathname ──stat──► mode/size/mtime
         ──lstat──► do not follow symlink
```

## Labs

- `04-01` / `04-02` — filled LTHW references (green on host)

```bash
make lab ID=04-01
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

- **PRIMARY:** POSIX.1 <sys/stat.h>
- See also track [REFERENCES.md](../REFERENCES.md)
