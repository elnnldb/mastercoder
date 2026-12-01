# API gateway — hardcore **gateway core** (Rust)

Become expert at **API gateway fundamentals** in Rust: edge vs mesh vs BFF,
route match & priority, upstream LB, health/outlier, JWT authn sketch, scope/RBAC
authz, token-bucket rate limit, request transforms, response status maps,
timeouts/retry budgets, circuit breakers, CORS preflight, API versioning,
access logs, plugin chain order, config hot-reload validation, and canary
traffic splits — all **host-testable without Envoy/Kong/nginx**.

> Product gateways (Envoy, Kong, nginx) are industry references — **not**
> required for these labs. Focus is portable gateway **core** algorithms.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/networks/api-gateway
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Gateway mindset](./00-gateway-mindset/) | Edge vs mesh vs BFF; fail-closed |
| 01 | [Route match](./01-route-match-path-method/) | Path prefix/exact + method |
| 02 | [Route priority](./02-route-priority-conflicts/) | Specificity / conflict order |
| 03 | [Upstream LB](./03-upstream-cluster-lb/) | Round-robin / weighted |
| 04 | [Health / outlier](./04-health-checks-outlier/) | Healthy set + ejection |
| 05 | [JWT authn sketch](./05-authn-jwt-gate-sketch/) | Bearer + exp structure |
| 06 | [Authz scope/RBAC](./06-authz-scope-rbac/) | Scope/role allow on route |
| 07 | [Rate limit](./07-rate-limit-token-bucket/) | Per-key token bucket |
| 08 | [Request transform](./08-request-transform-headers/) | Add/strip/rename headers |
| 09 | [Response filter](./09-response-filter-status-map/) | Status map + error envelope |
| 10 | [Timeout / retry](./10-timeout-retry-budget/) | Deadline + retry cap |
| 11 | [Circuit breaker](./11-circuit-breaker-sketch/) | Closed/open/half-open |
| 12 | [CORS preflight](./12-cors-preflight-policy/) | OPTIONS allow-origin |
| 13 | [API versioning](./13-api-versioning-strip/) | Path/header → rewrite |
| 14 | [Access log](./14-observability-access-log/) | Structured access event |
| 15 | [Plugin chain](./15-plugin-chain-order/) | Filter order invariants |
| 16 | [Config hot-reload](./16-config-hot-reload-validate/) | Validate before swap |
| 17 | [Canary split](./17-delivery-canary-traffic-split/) | Weight % canary traffic |

## Rules

- Rust only; domain track policy.
- Host tests only — no Envoy/Kong/nginx required.
- Real algorithms in labs (match, LB, token bucket, breaker FSM).
- Complete reference labs — blank & rebuild yourself (LTHW).
- Defensive/ops focus — no exploit kits.
