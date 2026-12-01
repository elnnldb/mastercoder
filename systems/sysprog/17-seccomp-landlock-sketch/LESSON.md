> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 17 — seccomp + Landlock sketch

Linux sandboxing hardcore path: **seccomp-BPF** filters syscalls; **Landlock** restricts filesystem reachability. This module simulates allowlists on the host — not loading real kernel filters.

## Mental model

**seccomp:** decide allow/kill on syscall number (+ optional arg checks). **Landlock:** path-prefix allow for read/write. Combine with capabilities (module 08).

## Diagram

```text
  process
    │ syscall(N)
    ▼
  seccomp table ── allow / errno / kill
    │
    ▼ open(path)
  landlock prefixes ── allow if under /app/data
```

## Labs

- `17-01` — seccomp allowlist decision
- `17-02` — Landlock path prefix allow

```bash
make lab ID=17-01
```

## Common Mistakes

Allowing `open` broadly then wondering about RCE; forgetting `execve` chains; confusing seccomp with SELinux labels.

## Checkpoint

1. What does seccomp filter?
2. What does Landlock restrict?
3. How do capabilities relate (module 08)?
4. Why simulate before enabling kill mode?

## Standards

- **PRIMARY:** Linux seccomp / libseccomp docs; Landlock LSM documentation
- See also track [REFERENCES.md](../REFERENCES.md)
