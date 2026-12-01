# 00 — Processes / fork-exec

## Mental model

```
fork duplicates address space + FD table; exec replaces image; wait reaps zombies.
```

## Rules that matter

1. After fork, both sides must know who closes which FDs.
2. Always wait/reap — zombies leak process table slots.
3. Check WIFEXITED / WIFSIGNALED before trusting exit codes.

## Diagram

```text
  parent
    │ fork
    ├── child ── execve(path, argv, envp)
    │              │
    │              ▼
    │           new image
    └── waitpid ──► reap status
```

## Labs

- `00-01` — Fork + waitpid status
- `00-02` — Exec + argv rebuild

```bash
make lab ID=00-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What does the child inherit?
2. Who becomes a zombie if parent never waits?
3. Why is execve argv[0] usually the program name?

## Standards

- **PRIMARY:** POSIX.1-2017 (IEEE Std 1003.1-2017) — fork/exec
- See also track [REFERENCES.md](../REFERENCES.md)
