# Standards & references — RPC systems

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-rpc-mindset` | JSON-RPC 2.0; gRPC over HTTP/2 (RFC 9113) | labs |
| `01-jsonrpc-envelope` | JSON-RPC 2.0 specification | labs |
| `02-correlation-pending` | JSON-RPC id; gRPC stream id / HTTP/2 practice | labs |
| `03-deadline-budget` | gRPC deadline / timeout propagation practice | labs |
| `04-idempotent-retry` | API idempotency practice; gRPC retry policy concepts | labs |
| `05-overload-shed` | Load shedding / adaptive concurrency practice | labs |
| `06-grpc-length-preface` | gRPC protocol; HTTP/2 RFC 9113 | labs |
| `07-status-code-map` | gRPC status codes | labs |
| `08-metadata-auth-gate` | gRPC metadata; RFC 6750 Bearer | labs |
| `09-stream-window` | HTTP/2 flow control concepts; gRPC streaming practice | labs |
| `10-method-route` | gRPC method path; JSON-RPC method dispatch | labs |
| `11-circuit-breaker` | Circuit breaker / resilience practice | labs |
| `12-delivery-semantics` | Enterprise integration patterns; RPC retry semantics | labs |
| `13-delivery-rpc-gate` | RPC service delivery readiness | labs |

Primary anchors:

- **JSON-RPC 2.0** — request/response/notification/error codes
- **gRPC** over **HTTP/2 (RFC 9113)** — length-preface, status trailers, metadata
- **RFC 6750** — Bearer tokens
- Companions: `networks/protocols` (08 gRPC sketch), `data/data-formats` (protobuf), `networks/api-gateway`, `engineering/sdk-libraries`
