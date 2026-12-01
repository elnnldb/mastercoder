# 15 — HSM / KMS envelope sketch

## Mental model

```
Envelope: KMS wraps DEK; DEK encrypts data.
```

## Rules that matter

1. Apps never persist raw DEKs next to ciphertext without wrap.
2. Use cloud KMS / HSM APIs in production — this is a local sketch.
3. Teaching stubs carry **NOT FOR PROD** warnings.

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

- `15-01` / `15-02` — see `src/lab_*.rs`

```bash
make lab 15-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: NIST SP 800-57 / PKCS #11 (envelope / HSM interfaces)
- Full map: [REFERENCES.md](../REFERENCES.md)
