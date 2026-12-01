# jql-evaluator

## Goal

Parse JQL-like `field = v` / `IN` / AND/OR/parens; eval against a field map.

## Run

```bash
cd projects/jql-evaluator
cargo test
```

## Acceptance

- [x] Tests with `cargo test`
- [x] Precedence AND > OR; parens override
- [x] Eval against `HashMap` of field → value

## Depends

Modules 08, 09.
