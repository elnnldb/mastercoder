# Standards & references — Fast query parsers

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-parser-mindset` | Industry practice (streaming parsers) | Lossy vs lossless; reject > truncate |
| `01-byte-span-zero-copy` | Industry practice (zero-copy views) | `Span{start,end}` |
| `02-lexer-handwritten` | **Unicode TR#31** idents (light); PEG / recursive-descent practice | Escape exactness |
| `03-streaming-chunk-reassembly` | Industry practice (NeedMore / incremental) | Partial tokens |
| `04-json-pointer-extract-lossless` | **[RFC 6901](https://datatracker.ietf.org/doc/html/rfc6901)** JSON Pointer; **[RFC 8259](https://datatracker.ietf.org/doc/html/rfc8259)** JSON | Extract without rewrite |
| `05-csv-rfc4180-exact` | **[RFC 4180](https://datatracker.ietf.org/doc/html/rfc4180)** CSV | Quoted commas / CRLF |
| `06-sql-subset-select-parse` | SQL grammar concepts (SELECT/WHERE); PEG / RD | Reject unknown |
| `07-sql-parameter-bind-positions` | SQL parameter binding industry practice | Preserve original + map |
| `08-jql-like-field-ops` | **Jira JQL** docs (industry vocabulary) | Sketch `=` / `IN` |
| `09-jql-precedence-parens` | Jira JQL precedence (industry); PEG practice | AND > OR + parens |
| `10-query-normalize-canonical` | Industry practice (canonicalization) | WS collapse; semantics kept |
| `11-error-offset-diagnostics` | Industry practice (byte → line/col) | Diagnostics |
| `12-fuzz-oracle-roundtrip` | Industry practice (encode/parse oracles) | Subset equality |
| `13-bomb-caps-depth-length` | Industry defensive practice (parser DoS caps) | Fail closed |
| `14-simd-whitespace-skip-sketch` | Industry SIMD WS-skip mental model | Correctness first; no nightly |
| `15-arena-ast-allocation` | Industry practice (bump / arena AST) | Node ids |
| `16-delivery-parser-bench-gate` | Industry practice (gates) | Throughput + correctness |

Primary anchors:

- **[RFC 4180 — CSV](https://datatracker.ietf.org/doc/html/rfc4180)**
- **[RFC 8259 — JSON](https://datatracker.ietf.org/doc/html/rfc8259)**
- **[RFC 6901 — JSON Pointer](https://datatracker.ietf.org/doc/html/rfc6901)**
- **SQL grammar concepts** — SELECT/WHERE teaching subset (not a full dialect claim)
- **[Atlassian JQL](https://support.atlassian.com/jira-software-cloud/docs/use-advanced-search-with-jira-query-language-jql/)** — industry vocabulary for field ops / precedence sketches
- **PEG / recursive-descent practice** — hand-written parsers
- **[Unicode TR#31](https://www.unicode.org/reports/tr31/)** — identifier guidance (labs stay ASCII-light)

Companion: [`../sql-rdbms/`](../sql-rdbms/), [`../data-formats/`](../data-formats/),
[`../../networks/messaging-ext/`](../../networks/messaging-ext/).
