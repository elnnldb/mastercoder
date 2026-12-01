# 08 — Token sender constrain

> **DEFENSIVE ONLY** — compare bearer-only vs DPoP/mTLS constrained. Reject unconstrained high-risk scopes.

## Mental model

Bearer tokens are stealable. High-risk scopes must require sender constraints (DPoP or mTLS). Teaching façade classifies presentation style and scopes.

## Diagram

```text
scope=payments:write  => require DPoP | mTLS
scope=profile:read    => bearer OK
bearer + high-risk    => unconstrained-high-risk DENY
```

## Labs

- `08-01` classify presentation (bearer / dpop / mtls)
- `08-02` reject unconstrained high-risk scopes

```bash
./scripts/run-lab.sh 08-01
```

## Common Mistakes

Treating DPoP as optional decoration; allowing refresh of high-risk scopes as pure bearer.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Policy façade — not a full token introspection service.

## Standards

- **PRIMARY:** RFC 9449, RFC 8705, OAuth security BCP
- See also track [REFERENCES.md](../REFERENCES.md)
