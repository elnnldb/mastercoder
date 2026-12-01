# 05 — JWT RS256 verify

> **DEFENSIVE ONLY** — RS256 sign/verify with PEM keys generated in-lab. Reject wrong key.

## Mental model

RS256 uses RSA PKCS#1 v1.5 + SHA-256. Verification must use the matching public key; wrong PEM fails closed.

## Diagram

```text
openssl RSA keygen --> PEM priv / pub
sign(priv, claims) --> JWT
verify(pub, JWT) OK; verify(other_pub) DENY
```

## Labs

- `05-01` generate RSA PEM + sign
- `05-02` verify / reject wrong key

```bash
./scripts/run-lab.sh 05-01
```

## Common Mistakes

Shipping private keys; accepting HS256 with RSA key material; skipping key-id rotation checks.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Teaching façade — not a JWKS distribution or full IdP.

## Standards

- **PRIMARY:** RFC 7518 RS256; RFC 7519
- See also track [REFERENCES.md](../REFERENCES.md)
