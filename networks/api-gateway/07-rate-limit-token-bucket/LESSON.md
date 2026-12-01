# 07 — Rate limit token bucket

Host-testable gateway **core** (no Envoy/Kong/nginx). Product proxies are industry references only.

## Mental model

Rate limit token bucket.

## Labs

- `07-01` — Token bucket (`lab_07_01_token_bucket`)
- `07-02` — Per-key buckets (`lab_07_02_per_key_buckets`)

```bash
make lab 07-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** Token-bucket industry practice; OWASP API4 unrestricted resource consumption
- See also track [REFERENCES.md](../REFERENCES.md)
