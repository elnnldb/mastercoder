# Fast query parsers — hardcore **lossless string & custom query parsing** (Rust)

Become expert at **fast, efficient, lossless** parsing in Rust: zero-copy spans,
handwritten lexers with exact escapes, streaming chunk reassembly (NeedMore),
JSON Pointer extract without rewriting the rest, RFC 4180 CSV round-trips,
SQL SELECT/WHERE subset ASTs (reject unknown), SQL bind maps that preserve
original text, JQL-like field ops + AND/OR precedence, canonical whitespace
normalize without semantic change, offset→line/col diagnostics, encode/parse
oracles, depth/length bomb caps (fail closed), SIMD-friendly whitespace skip
sketches (correctness first, no nightly), bump-arena ASTs, and delivery
throughput + correctness gates — all **host-testable** (`cargo test --workspace --lib`).

Companion tracks: [`../sql-rdbms/`](../sql-rdbms/), [`../data-formats/`](../data-formats/),
[`../../networks/messaging-ext/`](../../networks/messaging-ext/).

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/data/fast-query-parsers
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Parser mindset](./00-parser-mindset/) | Lossy vs lossless; reject > truncate |
| 01 | [Byte span zero-copy](./01-byte-span-zero-copy/) | Span `{start,end}` over `&str`/`&[u8]` |
| 02 | [Handwritten lexer](./02-lexer-handwritten/) | Idents/ops/strings; escape exactness |
| 03 | [Streaming reassembly](./03-streaming-chunk-reassembly/) | Partial token → NeedMore |
| 04 | [JSON Pointer extract](./04-json-pointer-extract-lossless/) | Path extract without rewrite |
| 05 | [CSV RFC 4180 exact](./05-csv-rfc4180-exact/) | Quoted commas / CRLF round-trip |
| 06 | [SQL subset SELECT](./06-sql-subset-select-parse/) | SELECT…WHERE AST; reject unknown |
| 07 | [SQL bind positions](./07-sql-parameter-bind-positions/) | Original text + bind map |
| 08 | [JQL-like field ops](./08-jql-like-field-ops/) | `project=` / `status IN (...)` |
| 09 | [JQL precedence](./09-jql-precedence-parens/) | AND/OR + parens |
| 10 | [Query normalize](./10-query-normalize-canonical/) | WS collapse; semantics preserved |
| 11 | [Error diagnostics](./11-error-offset-diagnostics/) | Byte offset → line/col |
| 12 | [Fuzz oracle](./12-fuzz-oracle-roundtrip/) | Encode→parse→encode equality |
| 13 | [Bomb caps](./13-bomb-caps-depth-length/) | Depth/length fail-closed |
| 14 | [SIMD WS skip sketch](./14-simd-whitespace-skip-sketch/) | Chunk classify; correctness first |
| 15 | [Arena AST](./15-arena-ast-allocation/) | Bump arena nodes |
| 16 | [Delivery bench gate](./16-delivery-parser-bench-gate/) | Throughput floor + suite gate |

## Capstones

See [`projects/`](./projects/).

## Rules

- Rust only; host-testable sketches — no nightly-only SIMD required.
- Complete reference labs — blank & rebuild yourself (LTHW).
- Lossless where claimed: reject / NeedMore > silent truncate.
- Industry JQL/SQL/CSV/JSON are vocabulary — teaching subsets, not full engines.
