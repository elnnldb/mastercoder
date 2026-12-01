# 07 — Hard links & symlinks

## Mental model

Hard links share an inode; symlinks are path aliases. lstat sees the link itself.

## Diagram

```text
inode ← hard link a, hard link b
symlink → path string (may dangle)
```

## Labs

- `07-01` / `07-02` — filled LTHW references (green on host)

```bash
make lab ID=07-01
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

- **PRIMARY:** POSIX.1 link/symlink/lstat
- See also track [REFERENCES.md](../REFERENCES.md)
