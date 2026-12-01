# 08 — Certs / PKI sketch

## Mental model

```
PEM armor + chain: leaf → intermediates → trust anchor.
```

## Rules that matter

1. Parse headers; mental model only.
2. Real X.509: use OS trust stores / rustls / webpki.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Labs

- `08-01` / `08-02` — see `src/lab_*.rs`

```bash
make lab 08-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: RFC 5280 (PKIX / X.509)
- Full map: [REFERENCES.md](../REFERENCES.md)
