# zero-copy-lexer

## Goal

Span-backed lexer; tokens borrow source (no String per token).

## Run

```bash
cd projects/zero-copy-lexer
cargo test
```

## Acceptance

- [x] Tests with `cargo test`
- [x] Tokens hold Span into original `&str`
- [x] Idents / ops / quoted strings (subset escapes)
- [x] Reject unknown bytes (no silent skip)

## Depends

Modules 01, 02.
