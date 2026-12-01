# Hardcore programmer alignment — Fast query parsers

Not “call serde and move on.” **Own lossless parse craft** — spans, lexers,
streaming reassembly, subset grammars, bind maps, diagnostics, oracles, caps,
and delivery gates.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| Span `{start,end}` zero-copy views | Rope / gap-buffer editors |
| Hand lexer idents/ops/escapes | Full Unicode TR#31 + ICU |
| NeedMore chunk reassembly | Async framed protocol stacks |
| JSON Pointer extract sketch | Full RFC 8259 DOM rewriter |
| RFC 4180 record round-trip | Excel dialect / locale CSV |
| SELECT…WHERE subset AST | Full SQL:2016 grammar |
| `$n` bind byte maps | Prepared-statement wire protocols |
| JQL-like `=` / `IN` / AND/OR | Full Jira JQL + functions |
| WS normalize outside strings | Locale-aware Unicode WS |
| Offset → line/col | LSP / fancy diagnostics UI |
| Encode↔parse oracle subset | Coverage-guided fuzz infra |
| Depth/length fail-closed caps | Full DoS red-team suites |
| Chunk WS classify (portable) | Nightly `std::simd` only paths |
| Bump arena AST ids | Typed arena graphs / generational |
| Throughput floor + suite gate | Full criterion CI dashboards |

## How the pieces fit

```
00 Mindset ──► 01 Spans ──► 02 Lexer ──► 03 Streaming ──► 04 JSON Pointer
        │
        └──── 05 CSV ──► 06 SQL AST ──► 07 Binds ──► 08 JQL ops ──► 09 Prec
                              │
         10 Normalize ──► 11 Diag ──► 12 Oracle ──► 13 Caps ──► 14 SIMD sketch
                              │
         15 Arena AST ──► 16 Delivery gate
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Fidelity | 00, 05, 12, 13 | Reject > truncate; honest round-trip |
| Zero-copy | 01, 04, 07, 15 | Spans / original text / arena ids |
| Streaming | 03 | NeedMore across chunks |
| Grammars | 02, 06, 08, 09 | Lex + RD; fail on unknown |
| Ops | 10, 11, 14, 16 | Canonicalize, diagnose, gate |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
