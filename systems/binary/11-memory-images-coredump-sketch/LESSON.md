# 11 — Memory images / coredump sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Post-crash triage needs “which mapping owns this VA?” and register/note blobs from the core. Wrong segment bounds or misparsed ELF notes send you debugging the wrong library — hours lost while prod keeps segfaulting on the same NULL.

## Mental model

A memory image is a list of `[start, end)` segments plus notes (metadata). VA lookup is a range search; notes are TLV-like headers with name/desc sizes.

## Diagram

```text
  Segments:
  [0x1000, 0x2000) text
  [0x2000, 0x3000) data
  [0x7fff0000, 0x7fff1000) stack

  find(va): first seg where start ≤ va < end

  ELF note header (sketch, LE u32s):
  | namesz | descsz | type | name…(namesz, NUL-terminated) | desc… |
     4B       4B      4B

  namesz includes the terminating NUL in the count (common ELF note rule)
```

## Labs

- `11-01` — VA → segment map (`lab_11_01_segment_map.c`)
- `11-02` — Note / PRSTATUS-like header parse (`lab_11_02_note_prstatus_sketch.c`)

```bash
make lab ID=11-01
```

Half-open ranges `[start, end)`. Reject notes when `12 + namesz` overruns the buffer.

## Common mistakes

Using inclusive `end`; forgetting NUL in `namesz`; assuming Linux `NT_PRSTATUS` layout equals every OS; treating sketch note bodies as portable register dumps.

## Checkpoint

1. How do you look up which segment owns a VA?
2. Does `namesz` include the terminating NUL in typical ELF notes?
3. What should `find_seg` return when `va` is outside every range?
4. Why parse `namesz`/`descsz`/`type` before copying the name bytes?
5. Why is this module marked FIDELITY / sketch rather than a real core parser?

## Standards

- **PRIMARY:** ELF core notes (System V); OS-specific core formats
- See also track [REFERENCES.md](../REFERENCES.md)
