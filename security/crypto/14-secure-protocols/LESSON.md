# 14 — Secure protocol design

## Mental model

```
Domain separation + transcript hash bind messages to context.
```

## Rules that matter

1. Prevent cross-protocol attacks.
2. Bind MACs/signatures to full conversation.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  see `src/lab_*.rs`
```

## Labs

- `14-01` / `14-02` — see `src/lab_*.rs`

```bash
make lab 14-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: RFC 8446 (TLS transcripts) / RFC 5869 (HKDF)
- Full map: [REFERENCES.md](../REFERENCES.md)
