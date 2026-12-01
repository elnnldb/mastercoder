# Error handling & exceptions (MasterCoder)

Production fallible paths: typed errors, errno retry, envelopes (RFC 7807 / JSON-RPC), redaction, partial failure, circuit breakers.

| Module | Focus |
|--------|--------|
| [`00-error-mindset/`](./00-error-mindset/) | panic vs Result vs exception abort boundary |
| [`01-typed-error-taxonomy/`](./01-typed-error-taxonomy/) | stable codes + domain enum |
| [`02-error-context-chain/`](./02-error-context-chain/) | source/cause wrap layers |
| [`03-result-composition/`](./03-result-composition/) | map/and_then early-return SM |
| [`04-panic-vs-recoverable/`](./04-panic-vs-recoverable/) | catch_unwind + poison host |
| [`05-errno-os-retry/`](./05-errno-os-retry/) | EINTR/short-write/EAGAIN map |
| [`06-retry-backoff-class/`](./06-retry-backoff-class/) | retryable + budget + jitter cap |
| [`07-validation-parse-errors/`](./07-validation-parse-errors/) | offset/span fail-closed |
| [`08-error-envelope-api/`](./08-error-envelope-api/) | HTTP/JSON-RPC problem details |
| [`09-log-redact-errors/`](./09-log-redact-errors/) | secret scrub from Display |
| [`10-partial-failure-agg/`](./10-partial-failure-agg/) | fail-fast vs continue-on-error |
| [`11-breaker-error-budget/`](./11-breaker-error-budget/) | sliding window trip/half-open |
| [`12-poison-cancel-errors/`](./12-poison-cancel-errors/) | mutex poison + cancel Err |
| [`13-delivery-error-gate/`](./13-delivery-error-gate/) | ship checklist fail-closed |

See [START_HERE.md](./START_HERE.md).
