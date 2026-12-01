# 17 — Security (defensive)

Memory safety ≠ application security. Experts still bound, validate, and redact.

## Rules

- **Untrusted input:** parse with explicit limits; never trust length prefixes blindly.
- **DoS:** cap allocations, timeouts, concurrency; use checked math for sizes.
- **Unicode:** slice on char boundaries — byte indexes panic or corrupt.
- **Secrets:** no `Debug` leaks; no `Clone` by default; overwrite on drop when feasible; never log tokens.
- **Unsafe:** audit every block; minimize surface.
- **Supply chain:** lockfiles, `cargo audit` / `cargo deny` in CI.


## Diagram

```text
Trust boundary
  untrusted input ──▶ validate/sanitize ──▶ core logic
                         │
                    deny by default
  secrets → vault/env (never repo) · least privilege
```

## Labs

- `17-01` — Length-prefixed frame + max size
- `17-02` — DoS bounds + Unicode truncate
- `17-03` — Secret hygiene (redacted Debug, Drop zeroize)

## Checkpoint

1. What is your max frame size and why?
2. Would `{:?}` on an error type leak a password?
3. Why is deriving `Clone` on a secret type a smell?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
