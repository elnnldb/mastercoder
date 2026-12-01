# 08 — Capabilities / sandbox sketch

## Mental model

```
Least privilege: drop rights early; close FDs; restrict filesystem.
```

## Rules that matter

1. Linux caps ≠ macOS sandbox — learn the *model*.
2. CLOEXEC prevents FD leaks across exec.
3. Checklists beat ad-hoc drops.

## Labs

- `08-01` — Privilege drop checklist
- `08-02` — FD CLOEXEC audit

```bash
make lab ID=08-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What is ambient authority?
2. Why CLOEXEC?
3. Can you re-acquire caps after drop?

## Standards

- **PRIMARY:** Linux capabilities(7); seccomp (kernel docs)
- See also track [REFERENCES.md](../REFERENCES.md)
