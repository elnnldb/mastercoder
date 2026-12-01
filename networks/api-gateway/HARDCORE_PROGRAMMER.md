# Hardcore programmer alignment — API gateway (core)

Not “click Kong Admin UI.” **Own the gateway core** — route match, priority,
upstream LB, health/outlier, JWT structure gates, scope/RBAC, token buckets,
header transforms, status maps, deadlines/retries, circuit breakers, CORS,
version rewrite, access logs, plugin order, config validate, canary splits.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| Path/method match + specificity | Full Envoy xDS / RDS control plane |
| Round-robin / weighted LB | Maglev / ring-hash production pickers |
| JWT header + exp structure sketch | Full JWS verify (JWKS, alg lock) |
| Token-bucket per key | Distributed Redis/cluster limiters |
| Circuit breaker FSM | Adaptive concurrency / outlier detectors |
| CORS preflight policy | Full browser CORS edge cases |
| Config IR validate + swap | Live xDS / Admin API products |
| Canary % split | Full progressive delivery platforms |

## How the pieces fit

```
00 Mindset ──► 01 Match ──► 02 Priority ──► 03 LB ──► 04 Health
        │
        └──── 05 JWT ──► 06 RBAC ──► 07 Rate limit ──► 08 Transform ──► 09 Response
                              │
         10 Timeout/retry ──► 11 Breaker ──► 12 CORS ──► 13 Version ──► 14 Access log
                              │
         15 Plugin order ──► 16 Config reload ──► 17 Canary split
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Placement | 00 | Edge vs mesh vs BFF; fail-closed |
| Routing | 01–02 | Exact > prefix; stable conflict order |
| Upstream | 03–04 | RR/weighted; healthy-only set |
| Identity | 05–06 | Bearer+exp sketch; scope/role gate |
| Protection | 07, 10–11 | Bucket, deadline, breaker FSM |
| Policy edge | 08–09, 12–13 | Transform, envelope, CORS, version |
| Ops | 14–17 | Access log, plugin order, reload, canary |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
