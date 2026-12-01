# 09 — Delivery API OAuth gate

> **DEFENSIVE ONLY** — suite selector combining PKCE + JWT + mTLS + OWASP checks.

## Mental model

Ship only when all critical flags are green. Unknown policy labels fail closed.

## Diagram

```text
flags: pkce_s256 · jwt_alg_allowlist · mtls_bind · owasp_gates · sender_constrain · ethics
all true => SHIP
any false / unknown label => DENY
```

## Labs

- `09-01` delivery suite gate
- `09-02` deny unknown labels / score cap

```bash
./scripts/run-lab.sh 09-01
```

## Common Mistakes

Shipping with partial flags; accepting unknown policy labels as no-ops.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Release gate façade — not a full IdP.

## Standards

- **PRIMARY:** track HARDCORE_PROGRAMMER bar
- See also track [REFERENCES.md](../REFERENCES.md)
