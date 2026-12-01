# 06 — API token lifecycle

**DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.**

## Mental model

Issue once, store a hash, rotate by issuing a new secret, revoke by tombstone — never store plaintext secrets at rest.

## Diagram

```text
  mint → active (TTL) → refresh? → revoke / expire
```

## Labs

- `06-01` — Issue + hash-at-rest (`lab_06_01_issue_hash_at_rest`)
- `06-02` — Rotate + revoke (`lab_06_02_rotate_revoke`)

```bash
make lab 06-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary (defensive / gates / fail-closed only)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** RFC 6750 Bearer; RFC 7662 introspection (high-level) — lifecycle
- See also track [REFERENCES.md](../REFERENCES.md)
