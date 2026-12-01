# 06 — Error Handling

Expert Rust fails **loudly, locally, and observably** — with types, not stringly `Box<dyn Error>` everywhere.

## Strategy (layers)

```
API / CLI boundary   → map to status codes / user messages; never leak internals
Application service  → Result<T, AppError> for expected failures
Domain               → validation Result; panic only for programmer bugs
Infrastructure       → wrap I/O; attach .source()
```

## Result vs panic

| Use | When |
|-----|------|
| `Result` | Expected: not found, validation, cancelled, permission |
| `panic!` / `unreachable!` | Invariant broken — bug |
| `unimplemented!` mid-refactor | Temporary only — never ship |

## Custom errors

Implement `Display` + `Error`. Prefer enums over string errors. Preserve `source()` for chains (like JS `cause`).

Libraries often use `thiserror`; apps often use `anyhow` at the edge — know both, choose deliberately.


## Diagram

```text
Result<T,E> ──▶ ? propagates
  map_err · context · thiserror/anyhow
  panic for bugs; Result for expected failure
```

## Labs

- `06-01` — Typed `AppError` + `find_scan`
- `06-02` — `source()` chain
- `06-03` — Domain → API boundary map

```bash
./scripts/run-lab.sh 06-01
```

## Checkpoint

1. Is “scan not found” a `Result` or a panic?
2. What belongs on every archive-job log line?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
