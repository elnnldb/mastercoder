# 15 — Security (expert floor)

Cap untrusted sizes. Check arithmetic. Scrub secrets.

## Mental model

```
length claim → reject if > max_payload before allocate
checked_add → nullopt on overflow
Secret dtor → zero memory
```


## Diagram

```text
Trust boundary
  untrusted input ──▶ validate/sanitize ──▶ core logic
                         │
                    deny by default
  secrets → vault/env (never repo) · least privilege
```

## Labs

- `15-01` — Parse untrusted input safely
- `15-02` — Overflow checks + secret scrub

```bash
make lab LAB=15-01
```

## Checkpoint

1. Why trust the length byte only after capping?
2. What goes wrong with silent `uint32` wrap in size math?
3. Why is logging a password a security bug even in “debug”?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
