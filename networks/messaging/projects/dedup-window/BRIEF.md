# dedup-window

## Goal

message-id idempotency window with expiry

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Accept first message-id; reject duplicates in window
- [ ] Expire entries past TTL
- [ ] Host-only

## Depends

Module 12.
