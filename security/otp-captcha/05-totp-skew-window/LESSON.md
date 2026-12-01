# 05 — TOTP clock-skew window

> **DEFENSIVE ONLY** — OTP verify / CAPTCHA issue-verify / lockout. No bypass kits or solver farms.

## Mental model

Host façades implement production OTP and bot-gate algorithms with assertable vectors.

## Diagram

```text
check T-1,T,T+1
skew > max → deny
```

## Labs

- `05-01` / `05-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 05-01
```

## Common Mistakes

Ignoring RFC vectors; accepting OTP without replay store; CAPTCHA without session bind; visual-only challenges; logging secrets.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes and RFC/assertable gates before ship.

## Standards

- **PRIMARY:** RFC 6238 §6 / skew practice
- See also track [REFERENCES.md](../REFERENCES.md)
