# 06 — mTLS client bind

> **DEFENSIVE ONLY** — bind `client_id` to cert SAN/CN. Reject SAN mismatch / expired flag.

## Mental model

OAuth mTLS client authentication (RFC 8705) ties the token request to a certificate identity. Teaching façade uses string SAN/CN + expiry flag — not a full X.509 stack.

## Diagram

```text
client_id  <-->  cert.SAN / CN
expired=true => DENY
SAN != expected => DENY
```

## Labs

- `06-01` bind client_id to SAN/CN
- `06-02` reject mismatch / expired

```bash
./scripts/run-lab.sh 06-01
```

## Common Mistakes

Matching CN only when SAN present; ignoring expiry; binding after token issue instead of at authn.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Identity-bind façade — not a TLS terminator or CA.

## Standards

- **PRIMARY:** RFC 8705
- See also track [REFERENCES.md](../REFERENCES.md)
