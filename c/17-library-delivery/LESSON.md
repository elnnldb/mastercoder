# 17 — Library Delivery

Public headers are a contract. Version macros, opaque types, and minimal `extern`
surface keep upgrades safe. Think ABI, not just API.

## Labs

- `17-01` — API versioning
- `17-02` — Header hygiene / ABI surface

## Checkpoint

1. What is an ABI break vs a source-compatible change?
2. Why avoid exposing struct layouts in public headers?
3. When do you bump major vs minor vs patch?
