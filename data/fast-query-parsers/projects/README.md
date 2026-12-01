# Capstone projects

Host-testable proofs for the fast-query-parsers track. Each project is a
**standalone** crate (`cd projects/<name> && cargo test`).

| Project | Goal |
|---------|------|
| [zero-copy-lexer](./zero-copy-lexer/) | Span-backed lexer; tokens borrow source |
| [sql-subset-parser](./sql-subset-parser/) | SELECT…WHERE subset AST + reject unknown |
| [jql-evaluator](./jql-evaluator/) | Parse JQL-like expr; eval against field map |
| [csv-roundtrip](./csv-roundtrip/) | RFC 4180 fields encode↔parse equality |
| [streaming-json-pointer](./streaming-json-pointer/) | Chunked feed + pointer extract span |
| [parser-bench-harness](./parser-bench-harness/) | Correctness suite + throughput floor gate |
