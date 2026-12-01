# 01 — Hashing & integrity

## Mental model

```
Hash digests detect change; they are not MACs (no key).
```

## Rules that matter

1. Use SHA-256+; avoid MD5/SHA-1 for security.
2. Prefer `ring` / OS crypto for production.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  message ──► H ──► digest
                 │
                 └── integrity / fingerprint (not encryption)
```

## Labs

- `01-01` / `01-02` — see `src/lab_*.rs`

```bash
make lab 01-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: FIPS 180-4 (Secure Hash Standard)
- Full map: [REFERENCES.md](../REFERENCES.md)
