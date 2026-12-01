# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — Codegen mindset
- [ ] 00-01 Pipeline stages
- [ ] 00-02 IR node sketch

## 01 — Schema AST
- [ ] 01-01 Tokenize schema
- [ ] 01-02 Parse SEQUENCE

## 02 — Type mapping
- [ ] 02-01 ASN.1 → Rust
- [ ] 02-02 ASN.1 → Java

## 03 — Encoding-aware IR
- [ ] 03-01 Attach encoding rule
- [ ] 03-02 Rule affects emit

## 04 — Rust emit
- [ ] 04-01 Emit Rust struct
- [ ] 04-02 Emit codec stubs

## 05 — Java emit
- [ ] 05-01 Emit Java class
- [ ] 05-02 Emit Java record

## 06 — Multi-target backend
- [ ] 06-01 Emitter trait
- [ ] 06-02 Dispatch targets

## 07 — Name mangling / packages
- [ ] 07-01 Mangle identifier
- [ ] 07-02 Module → path

## 08 — Optional / presence
- [ ] 08-01 OPTIONAL → Option
- [ ] 08-02 Presence bitmap notes

## 09 — Constraint codegen
- [ ] 09-01 SIZE constraint
- [ ] 09-02 RANGE validate

## 10 — Golden roundtrip
- [ ] 10-01 Generate fixture
- [ ] 10-02 Parse against golden

## 11 — Versioning / compat
- [ ] 11-01 Additive fields
- [ ] 11-02 Reserved tags

## 12 — Tooling CLI
- [ ] 12-01 Argv parse
- [ ] 12-02 Schema → out dir

## 13 — Testing oracle
- [ ] 13-01 Field-set extract
- [ ] 13-02 Compare emitters

## 14 — Security codegen
- [ ] 14-01 Reject huge SIZE
- [ ] 14-02 Recursion depth

## 15 — Delivery / SDK packaging
- [ ] 15-01 Crate layout
- [ ] 15-02 JAR layout sketch

## Capstones
- [ ] projects/* BRIEF acceptance
