# streaming-json-pointer

## Goal

Buffer chunks until a complete JSON object sketch is available; extract via pointer span.

## Run

```bash
cd projects/streaming-json-pointer
cargo test
```

## Acceptance

- [x] Tests with `cargo test`
- [x] NeedMore until balanced `{}`
- [x] Pointer extract returns span into reassembled buffer

## Depends

Modules 03, 04.
