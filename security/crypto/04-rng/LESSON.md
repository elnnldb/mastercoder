# 04 — RNG / secrets

## Mental model

```
Use CSPRNG (`getrandom` / `ring::SystemRandom`) — never `rand::thread_rng` for secrets.
```

## Rules that matter

1. Refuse short tokens.
2. Prefer URL-safe encoding for tokens in URLs/headers.
3. Teaching stubs carry **NOT FOR PROD** warnings.

## Diagram

```text
  see `src/lab_*.rs`
```

## Labs

- `04-01` / `04-02` — see `src/lab_*.rs`

```bash
make lab 04-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What asset does this module protect?
2. What fails if you skip authentication?
3. Why is a teaching cipher unsafe in production?

## Standards

- Primary: NIST SP 800-90A Rev. 1 (DRBG)
- Full map: [REFERENCES.md](../REFERENCES.md)
