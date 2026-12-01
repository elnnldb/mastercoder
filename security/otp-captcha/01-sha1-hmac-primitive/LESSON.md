# 01 — SHA-1 + HMAC primitive

> **DEFENSIVE ONLY** — OTP verify / CAPTCHA issue-verify / lockout. No bypass kits or solver farms.

## Mental model

Host façades implement production OTP and bot-gate algorithms with assertable vectors.

## Diagram

```text
msg → SHA1
key→HMAC-SHA1→20 bytes
DT offset → 31-bit int
```

## Labs

- `01-01` / `01-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** FIPS 180-1 SHA-1; RFC 2104 HMAC
- See also track [REFERENCES.md](../REFERENCES.md)
