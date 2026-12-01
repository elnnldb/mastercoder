# 04 — JWT HS256 verify

> **DEFENSIVE ONLY** — real HMAC-SHA256 sign/verify via `jsonwebtoken`. Alg allowlist: HS256 only.

## Mental model

HS256 uses a shared secret. Accepting `alg=none` or asymmetric algs with a symmetric key is classic JWT confusion.

## Diagram

```text
header{alg:HS256} . payload . HMAC-SHA256(secret)
verify: allowlist = {HS256}; reject none / RS256 / empty
```

## Labs

- `04-01` sign + verify HS256
- `04-02` reject none / alg confusion

```bash
./scripts/run-lab.sh 04-01
```

## Common Mistakes

Trusting header `alg`; accepting `none`; using weak secrets; skipping `exp`/`aud` in production (facade may omit).

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Teaching façade for alg allowlists — not a full IdP token service.

## Standards

- **PRIMARY:** RFC 7519 / 7515; OWASP JWT cheat sheet
- See also track [REFERENCES.md](../REFERENCES.md)
