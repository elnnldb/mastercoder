# 00 — API OAuth / JWT mindset

> **DEFENSIVE ONLY** — validate / fail-closed. No token theft, credential stuffing, or MFA bypass.

## Mental model

OAuth delegates authorization; JWT carries claims; mTLS binds the client. Mixing their purposes causes silent security holes.

## Diagram

```text
  Client ---- OAuth (authz code + PKCE) ----> AS
    |                                          |
    |  access token (JWT / opaque)             |
    v                                          v
  API  <---- JWT verify / DPoP / mTLS ----  RS
```

## Labs

- `00-01` threat boundaries (oauth vs jwt vs mtls)
- `00-02` ethics deny list

```bash
./scripts/run-lab.sh 00-01
```

## Common Mistakes

Treating JWT as session cookie; using OAuth for crypto identity; skipping mTLS when high-risk scopes demand sender constraint.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named purpose boundaries before any token plumbing ships.

## Standards

- **PRIMARY:** OAuth 2.1 roles; ethics boundary
- See also track [REFERENCES.md](../REFERENCES.md)
