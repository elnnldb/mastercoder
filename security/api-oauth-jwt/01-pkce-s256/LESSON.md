# 01 — PKCE S256

> **DEFENSIVE ONLY** — generate / verify code_challenge. Reject `plain` when S256 required.

## Mental model

PKCE binds the token exchange to the client that started the authz code flow. S256 is `BASE64URL(SHA256(verifier))`.

## Diagram

```text
verifier (43-128) --SHA256--> digest --b64url--> code_challenge
AS stores challenge; token req must present matching verifier
plain method REJECTED when policy = S256
```

## Labs

- `01-01` generate verifier + S256 challenge
- `01-02` verify / reject plain / empty

```bash
./scripts/run-lab.sh 01-01
```

## Common Mistakes

Accepting `plain` for public clients; short verifiers; non-URL-safe base64; logging verifiers.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes before authz-code exchange ships.

## Standards

- **PRIMARY:** RFC 7636
- See also track [REFERENCES.md](../REFERENCES.md)
