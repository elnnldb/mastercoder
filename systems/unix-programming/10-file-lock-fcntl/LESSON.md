# 10 — Advisory file locks

## Mental model

fcntl F_SETLK advisory locks; cooperating processes only — not mandatory security.

## Diagram

```text
F_RDLCK / F_WRLCK / F_UNLCK on (fd, offset, len)
  advisory ⇒ ignoreable by non-cooperators
```

## Labs

- `10-01` / `10-02` — filled LTHW references (green on host)

```bash
make lab ID=10-01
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

- **PRIMARY:** POSIX.1 fcntl locking
- See also track [REFERENCES.md](../REFERENCES.md)
