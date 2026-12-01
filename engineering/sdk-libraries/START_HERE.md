# Start here

Goal: **hardcore mastery** of building **SDKs and libraries** others consume —
API design, SemVer, packaging, docs, compatibility, and multi-language wrapper mindset —
in **Rust**.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples** with `#[cfg(test)]` contracts. No empty TODOs.

1. Read `LESSON.md`
2. Run tests green (`cargo test` / `make lab`)
3. Study WHY comments
4. Blank bodies; rebuild blind
5. Mark `progress/TRACK.md` only when you can teach

## Session 1

```bash
cd mastercoder/engineering/sdk-libraries
make lab 00-01
# or: cargo test -p m00_library_mindset --lib
```

## Path

```
00–04   mindset, API surface, SemVer, errors, builders
05–09   sync/async, HTTP SDK, auth, pages, OpenAPI IR
10–13   FFI, wrappers, docs/examples, Cargo features
14–16   contracts, supply chain, publish/delivery
projects/  proof
```

## Next action

Open `00-library-mindset/src/lab_00_01_library_vs_app.rs`, run green, then wipe and rebuild.
