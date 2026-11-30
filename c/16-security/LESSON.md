# 16 — Security

Treat all external input as hostile. Bounds-check copies. Cap lengths. Never trust
NUL-terminated attacker data.

## Labs

- `16-01` — Bounds-checked copy
- `16-02` — Safe untrusted parse

## Checkpoint

1. Why is `gets` removed / forbidden?
2. What is an integer overflow before `malloc(n * size)`?
3. How do you reject oversize length fields?
