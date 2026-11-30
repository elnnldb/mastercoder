# 07 — Preprocessor

Macros are textual — hygiene (parentheses, `do { } while (0)`) prevents surprises.
X-macros keep enums/strings/tables in sync.

## Labs

- `07-01` — Macro hygiene
- `07-02` — X-macros

## Checkpoint

1. Why wrap multi-statement macros in `do { } while (0)`?
2. What does `#x` do in a macro?
3. When should you prefer an `inline` function over a macro?
