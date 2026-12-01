# 03 — DPoP proof sketch

> **DEFENSIVE ONLY** — require DPoP JWT header/payload fields. Teaching façade, not full proof crypto.

## Mental model

DPoP proofs bind an access token to a key and to a specific HTTP method + URI. Missing `typ`, `jti`, `htm`, `htu`, or `iat` must fail closed.

## Diagram

```text
DPoP JWT
  header: typ=dpop+jwt, alg, jwk
  payload: jti, htm, htu, iat[, ath]
RS checks method+URL match request; reject missing fields
```

## Labs

- `03-01` header required fields
- `03-02` payload required fields + htu/htm match

```bash
./scripts/run-lab.sh 03-01
```

## Common Mistakes

Accepting `typ=JWT`; skipping `jti` uniqueness; not binding `htu` to the resource URL.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Field façades — signature verification is sketched / deferred to JWT modules.

## Standards

- **PRIMARY:** RFC 9449
- See also track [REFERENCES.md](../REFERENCES.md)
