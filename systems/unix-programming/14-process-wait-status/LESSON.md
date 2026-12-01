# 14 — wait status macros

## Mental model

waitpid fills status; WIFEXITED/WEXITSTATUS vs WIFSIGNALED/WTERMSIG.

## Diagram

```text
child exits ──WIFEXITED──► code
       signal ──WIFSIGNALED──► signo
```

## Labs

- `14-01` / `14-02` — filled LTHW references (green on host)

```bash
make lab ID=14-01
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

- **PRIMARY:** POSIX.1 waitpid; <sys/wait.h>
- See also track [REFERENCES.md](../REFERENCES.md)
