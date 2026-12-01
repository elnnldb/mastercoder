# Standards & references — API gateway (core)

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-gateway-mindset` | Edge / mesh / BFF industry practice; fail-closed ops | Placement + defaults |
| `01-route-match-path-method` | **RFC 9110** HTTP Semantics (methods, target) | Path + method match |
| `02-route-priority-conflicts` | Envoy route matching / specificity (industry) | Exact > prefix |
| `03-upstream-cluster-lb` | Envoy cluster LB concepts (industry) | RR / weighted |
| `04-health-checks-outlier` | Envoy health checking / outlier detection (industry) | Healthy set |
| `05-authn-jwt-gate-sketch` | **RFC 7519** JWT (structure); OWASP API1/API2 high-level | Header + exp sketch |
| `06-authz-scope-rbac` | OAuth 2.0 scopes (high-level); OWASP API5 | Scope/role allow |
| `07-rate-limit-token-bucket` | Token-bucket industry practice; OWASP API4 | Per-key bucket |
| `08-request-transform-headers` | **RFC 9110** header fields | Add/strip/rename |
| `09-response-filter-status-map` | **RFC 9110** status codes; API error envelopes | Map + envelope |
| `10-timeout-retry-budget` | Envoy timeout/retry concepts (industry) | Deadline + budget |
| `11-circuit-breaker-sketch` | Circuit-breaker industry pattern (Nygard) | Closed/open/half-open |
| `12-cors-preflight-policy` | Fetch CORS (WHATWG); **RFC 9110** OPTIONS | Allow-origin |
| `13-api-versioning-strip` | **OpenAPI 3.x** as contract edge; path/header versioning | Strip → rewrite |
| `14-observability-access-log` | Structured logging practice; Envoy access log (industry) | Access event |
| `15-plugin-chain-order` | Kong/Envoy filter chain order (industry) | Auth before limit |
| `16-config-hot-reload-validate` | Config validate-before-swap ops practice | IR + atomic swap |
| `17-delivery-canary-traffic-split` | Progressive delivery / canary (industry) | Weight % split |

Primary anchors:

- **[RFC 9110](https://www.rfc-editor.org/rfc/rfc9110)** — HTTP Semantics (methods, status, headers)
- **[RFC 6455](https://www.rfc-editor.org/rfc/rfc6455)** — WebSocket (optional gateway upgrade sketch vocabulary)
- **[RFC 7519](https://www.rfc-editor.org/rfc/rfc7519)** — JSON Web Token (structure; labs do **not** require full crypto verify)
- **[OpenAPI 3.x](https://spec.openapis.org/oas/latest.html)** — contract edge for routed APIs
- **[OWASP API Security Top 10](https://owasp.org/www-project-api-security/)** — high-level threat map (authn/z, rate limit, etc.)
- **Industry concepts (not product lock-in):** Envoy Proxy (routes, clusters, filters), Kong (plugin chain) — vocabulary only
