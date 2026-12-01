# 02 — OAuth PAR + RAR sketch

> **DEFENSIVE ONLY** — fail-closed field catalogs for PAR and RAR. Not a full AS.

## Mental model

PAR pushes authz params to the AS and returns a `request_uri`. RAR carries rich `authorization_details` objects. Both demand allowlisted fields.

## Diagram

```text
Client --PAR--> AS: client_id, redirect_uri, code_challenge, ...
AS <-- request_uri --
Client --authz--> AS?request_uri=...
RAR: authorization_details[{type, actions, locations, ...}]
unknown field => DENY
```

## Labs

- `02-01` PAR required-field parser
- `02-02` RAR authorization_details catalog

```bash
./scripts/run-lab.sh 02-01
```

## Common Mistakes

Accepting unknown PAR keys; empty `type` in RAR; treating PAR as optional decoration.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Field-catalog façades — not a full IdP / AS.

## Standards

- **PRIMARY:** RFC 9126 (PAR), RFC 9396 (RAR)
- See also track [REFERENCES.md](../REFERENCES.md)
