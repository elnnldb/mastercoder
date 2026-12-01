# 14 — Production partial parse

TCP gives you byte streams, not messages: returning an error on a truncated header is how you break under packet boundaries. Production readers return **need-more-data**, assemble across reads, then parse only when a full frame is present.

## Mental model

Buffer → try parse → if incomplete, **NEED_MORE** and wait; if complete, consume `N` bytes and advance. Never interpret a truncated length/header as a valid frame.

## Diagram

```text
  Socket read                         Reassembly buffer
    │                                    │
    │  chunk1 (partial header)           │
    │───────────────────────────────────►│  NEED_MORE
    │  chunk2 (rest of frame)            │
    │───────────────────────────────────►│  OK → emit frame, shift buf

  States:
    EMPTY ──append──► PARTIAL ──enough──► COMPLETE → consume → EMPTY
                         │
                         └── still short → NEED_MORE (not ERROR)

  Rule: truncated header ⇒ NEED_MORE; oversize / corrupt ⇒ ERROR
```

## Labs

- `14-01` — Partial frame assemble (`lab_14_01_partial_frame_assemble.c`)
- `14-02` — Need-more-data (`lab_14_02_need_more_data.c`)

```bash
make lab ID=14-01
```

## Common Mistakes

Treating short reads as fatal; parsing length from 1–3 bytes of a u32; forgetting to compact the buffer after a successful consume.

## Checkpoint

1. When do you return need-more instead of an error?
2. Why must you not parse a truncated header as if it were complete?
3. What do you do with leftover bytes after consuming one full frame?
4. How do oversize length and incomplete length differ in handling?

## Standards

- **PRIMARY:** Industry practice (streaming / partial parse)
- See also track [REFERENCES.md](../REFERENCES.md)
