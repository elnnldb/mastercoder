# Start here

Goal: **hardcore mastery** of schema → code generation (ASN.1 / related schemas → Rust, Java, and other targets).

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples** with `#[cfg(test)]` contracts. No empty TODOs.

1. Read `LESSON.md`
2. Run tests green
3. Study WHY comments
4. Blank bodies; rebuild blind
5. Mark `progress/TRACK.md` only when you can teach

## Session 1

```bash
cd mastercoder/data/schema-codegen
cargo test -p m00_codegen_mindset
make lab 00
```

## Path

```
00–03   pipeline IR, schema AST, type map, encoding-aware IR
04–07   Rust/Java emit, pluggable backends, name hygiene
08–11   OPTIONAL/presence, constraints, goldens, versioning
12–15   CLI, oracle, defensive limits, SDK packaging
projects/  proof
```

Encoding rules deep-dive lives in sibling track:
[`../data-formats/ASN1_ENCODING.md`](../data-formats/ASN1_ENCODING.md) ·
[`../data-formats/REFERENCES.md`](../data-formats/REFERENCES.md).

## Next action

Open `00-codegen-mindset/src/lab_00_01_pipeline_stages.rs`, run green, then wipe and rebuild.
