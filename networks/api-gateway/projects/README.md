# Capstone projects

Briefs only — you write the code. Host-testable gateway **core** (no Envoy/Kong/nginx required).

| Project | Goal |
|---------|------|
| [route-compiler](./route-compiler/) | Compile path/method rules → priority-ordered matcher |
| [token-bucket-limiter](./token-bucket-limiter/) | Per-key token bucket with refill + deny metrics |
| [jwt-gate-sim](./jwt-gate-sim/) | Bearer + structural JWT/exp gate (no crypto verify) |
| [circuit-breaker-lab](./circuit-breaker-lab/) | Closed/open/half-open breaker harness |
| [plugin-pipeline](./plugin-pipeline/) | Ordered filter chain with invariants |
| [canary-split-router](./canary-split-router/) | Percent weight stable/canary upstream pick |
