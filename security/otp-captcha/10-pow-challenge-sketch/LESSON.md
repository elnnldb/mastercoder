# 10 — PoW challenge sketch

> **DEFENSIVE ONLY** — OTP verify / CAPTCHA issue-verify / lockout. No bypass kits or solver farms.

## Mental model

Host façades implement production OTP and bot-gate algorithms with assertable vectors.

## Diagram

```text
prefix||nonce → stamp
leading zero bits ≥ diff
```

## Labs

- `10-01` / `10-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 10-01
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

- **PRIMARY:** Hashcash-style PoW interface
- See also track [REFERENCES.md](../REFERENCES.md)
