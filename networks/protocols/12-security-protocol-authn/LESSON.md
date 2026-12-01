# 12 — Security / authn (defensive)

Empty bearers and challenge strings that echo secrets are classic auth foot-guns: gateways accept `Authorization: Bearer ` and log `WWW-Authenticate` with credentials. Shape-check tokens and keep challenges non-secret — defense only, no bypass recipes.

## Mental model

Bearer tokens have a required shape (non-empty, expected charset/prefix). Challenges advertise mechanisms/parameters to clients; they must never carry the shared secret itself.

## Diagram

```text
  Client                              Resource / AS
    │                                    │
    │  Authorization: Bearer <token>     │
    │───────────────────────────────────►│  reject empty / malformed
    │                                    │
    │  401 + WWW-Authenticate: …         │
    │◄───────────────────────────────────│  challenge ≠ secret

  Bearer shape (defensive):
    "Bearer" SP token-chars+     → OK
    "Bearer" SP                  → REJECT
    missing scheme               → REJECT

  Challenge: mechanism + params (realm, charset…) — no password material
```

## Labs

- `12-01` — Bearer token shape (`lab_12_01_bearer_token_shape.c`)
- `12-02` — Challenge format sketch (`lab_12_02_challenge_format_sketch.c`)

```bash
make lab ID=12-01
```

## Common Mistakes

Trimming then accepting zero-length tokens; putting passwords in challenge params; logging raw Authorization headers.

## Checkpoint

1. Why reject an empty bearer even if the scheme string is present?
2. What belongs in a challenge vs what must stay a secret?
3. Why is this module defensive shape-checking only (no “bypass” content)?
4. What should happen to malformed `Authorization` before any upstream call?

## Standards

- **PRIMARY:** RFC 4422 (SASL); RFC 8446 (TLS)
- See also track [REFERENCES.md](../REFERENCES.md)
