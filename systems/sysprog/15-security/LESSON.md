# 15 — Security

## Mental model

```
TOCTOU races, path traversal, leftover secrets in memory.
```

## Rules that matter

1. openat + O_NOFOLLOW patterns.
2. Jail paths under a root.
3. explicit_bzero / memset_s style wipe.

## Diagram

```text
  app ── request ──► secrets engine / HSM
                         │
                         ▼
                    lease + TTL + secret
                         │
              renew ─────┼───── revoke
                         ▼
                      expire
```

## Labs

- `15-01` — Path jail
- `15-02` — Credential wipe

```bash
make lab ID=15-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. TOCTOU example?
2. Why not realpath alone?
3. Volatile wipe caveat?

## Standards

- **PRIMARY:** POSIX privileges; Linux LSM / hardening docs
- See also track [REFERENCES.md](../REFERENCES.md)
