# 03 — SOCKS5 handshake

## Mental model

Defensive host façades: parse headers, enforce caps, allowlists, fail-closed on partial input. No live network in labs.

## Diagram

```text
wire bytes → length cap → parse header → policy gate → admit/deny
```

## Labs

Includes CONNECT request parsing (`03-03`) for IPv4/domain ATYP.

- `03-01` / `03-02` — failure modes and gates

```bash
./scripts/run-lab.sh 03-01
```

## Common Mistakes

Ignoring declared lengths; trusting TLV without bounds; skipping allowlists; shipping without delivery gate.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes, caps, and assertable gates before ship.

## Standards

- **PRIMARY:** RFC 1928 SOCKS5
- Notes: method negotiation
- See also track [REFERENCES.md](../REFERENCES.md)
