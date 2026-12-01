# 16 — Security

Treat all external input as hostile. Bounds-check copies. Cap lengths. Never trust
NUL-terminated attacker data.


## Diagram

```text
Trust boundary
  untrusted input ──▶ validate/sanitize ──▶ core logic
                         │
                    deny by default
  secrets → vault/env (never repo) · least privilege
```

## Labs

- `16-01` — Bounds-checked copy
- `16-02` — Safe untrusted parse

## Checkpoint

1. Why is `gets` removed / forbidden?
2. What is an integer overflow before `malloc(n * size)`?
3. How do you reject oversize length fields?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
