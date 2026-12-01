# net-client

**Proves:** URLProtocol mock transport + retry/status mapping. Module 05.

Host-testable HTTP client: stub responses via `URLProtocol` / transport port,
map 401/404/429/5xx, decide retry without hitting the wire.
