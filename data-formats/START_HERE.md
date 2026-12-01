# Start here

Goal: **hardcore mastery** of streaming parsers and data formats.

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
cd mastercoder/data-formats
cargo test -p m00_streaming_mindset
make lab 00
```

## Path

```
00–05   streams, framing, JSON, protobuf floor
06–11   ASN.1, CSV, evolution, zero-copy, backpressure
12–16   fuzz, goldens, partial msgs, DoS limits, registry
projects/  proof
```

## Next action

Open `00-streaming-mindset/src/lab_00_01_incremental_consume.rs`, run green, then wipe and rebuild.
