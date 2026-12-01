# 07 — OWASP API Top 10 gates

> **DEFENSIVE ONLY** — catalog API1–API10 style gates as `Result<(), &'static str>`.

## Mental model

Each OWASP API risk becomes a named fail-closed check: BOLA object-id mismatch, BFLA role, mass-assignment deny-list, rate-limit flag, etc.

## Diagram

```text
API1 BOLA  : token.sub owns object_id?
API5 BFLA  : role allows admin op?
API6 Mass  : field not in deny-list?
API4 Rate  : rate_limited flag clear?
...
any fail => DENY
```

## Labs

- `07-01` BOLA / BFLA / mass-assignment
- `07-02` remaining Top-10 style gates + suite

```bash
./scripts/run-lab.sh 07-01
```

## Common Mistakes

Trusting client-supplied object ids; missing role checks on admin routes; allow-by-default mass assignment.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Gate catalog façade — not a full WAF or API gateway.

## Standards

- **PRIMARY:** OWASP API Security Top 10
- See also track [REFERENCES.md](../REFERENCES.md)
