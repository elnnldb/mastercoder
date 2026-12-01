# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — parser mindset
- [ ] 00-01 Lossy vs lossless
- [ ] 00-02 Reject vs truncate

## 01 — byte span zero-copy
- [ ] 01-01 Span over &str
- [ ] 01-02 Span over &[u8]

## 02 — handwritten lexer
- [ ] 02-01 Idents and ops
- [ ] 02-02 String escapes exact

## 03 — streaming chunk reassembly
- [ ] 03-01 Partial token need-more
- [ ] 03-02 Chunk feed complete

## 04 — JSON Pointer extract lossless
- [ ] 04-01 Pointer path parse
- [ ] 04-02 Extract without rewrite

## 05 — CSV RFC 4180 exact
- [ ] 05-01 Quoted commas
- [ ] 05-02 CRLF round-trip fields

## 06 — SQL subset SELECT parse
- [ ] 06-01 SELECT WHERE AST
- [ ] 06-02 Reject unknown

## 07 — SQL parameter bind positions
- [ ] 07-01 Bind map positions
- [ ] 07-02 Preserve original text

## 08 — JQL-like field ops
- [ ] 08-01 project = X
- [ ] 08-02 status IN (...)

## 09 — JQL precedence & parens
- [ ] 09-01 AND/OR precedence
- [ ] 09-02 Parens grouping

## 10 — query normalize canonical
- [ ] 10-01 Whitespace collapse
- [ ] 10-02 Semantics preserved

## 11 — error offset diagnostics
- [ ] 11-01 Byte to line/col
- [ ] 11-02 Error with offset

## 12 — fuzz oracle roundtrip
- [ ] 12-01 Encode→parse→encode
- [ ] 12-02 Oracle subset equality

## 13 — bomb caps depth/length
- [ ] 13-01 Depth cap fail-closed
- [ ] 13-02 Length cap no silent drop

## 14 — SIMD whitespace skip sketch
- [ ] 14-01 Chunk classify whitespace
- [ ] 14-02 Skip ASCII whitespace

## 15 — arena AST allocation
- [ ] 15-01 Bump arena alloc
- [ ] 15-02 AST nodes in arena

## 16 — delivery parser bench gate
- [ ] 16-01 Throughput floor
- [ ] 16-02 Correctness suite gate

## Capstones
- [ ] zero-copy-lexer
- [ ] sql-subset-parser
- [ ] jql-evaluator
- [ ] csv-roundtrip
- [ ] streaming-json-pointer
- [ ] parser-bench-harness
