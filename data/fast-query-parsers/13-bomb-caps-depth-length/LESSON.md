# 13 — Bomb caps depth/length

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: depth/length caps — fail closed.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Industry defensive practice (parser DoS caps); fail-closed
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  nested / long input
       |
       v
  depth>MAX or len>MAX --> Err (fail closed)
  accepted input never silently truncated
```

## Labs

- `lab_13_01_depth_cap_fail_closed` — Depth cap fail-closed
- `lab_13_02_length_cap_no_silent_drop` — Length cap no silent drop

```bash
make lab 13-01
# or: cargo test -p m13_bomb_caps_depth_length --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m13_bomb_caps_depth_length` or `make lab 13`
3. Study implementations + comments line by line.
4. Wipe function bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Silent truncate instead of reject / NeedMore.
- Copying bytes when a Span would suffice.
- Changing string escape bytes during “normalize.”
- Accepting unknown SQL/JQL constructs instead of fail-closed.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep lossless claims honest (reject > truncate)?
