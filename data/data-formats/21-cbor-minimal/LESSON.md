# 21 — CBOR minimal decode

CBOR (RFC 8949) packs typed values into compact major-type headers. Hardcore parsers read the initial byte, enforce size caps, and fail closed on reserved/indefinite forms when policy forbids them.

## Mental model

**Initial byte** = high 3 bits major type + low 5 bits additional info. Additional info 24–27 means 1/2/4/8-byte length/value follows. Indefinite (31) is a separate policy gate.

## Diagram

```text
  byte0
  ┌────────┬─────────────┐
  │ major3 │ additional5 │
  └────────┴─────────────┘
       │            │
       │            ├─ 0..23  → value inline
       │            ├─ 24..27 → 1/2/4/8-byte follow
       │            └─ 31     → indefinite (policy?)
       │
       ├─ 0 unsigned  1 negative  2 bytes  3 text
       ├─ 4 array     5 map       6 tag    7 simple/float

  Policy: max_bytes / max_len → reject (bomb cap)
```

## Labs

- `21-01` — Decode major/additional + unsigned/bytes/text/array header
- `21-02` — Enforce indefinite deny + size bomb caps

```bash
./scripts/run-lab.sh 21-01
```

## Common Mistakes

Trusting lengths without caps; accepting indefinite when product policy is definite-only; conflating major type 7 float with simple values.

## Checkpoint

1. Where are major type bits in the initial byte?
2. When does additional info require follow bytes?
3. Why deny indefinite under hostile input?
4. What bomb caps belong on bytes/text/array?

## Standards

- **PRIMARY:** RFC 8949 (CBOR)
- See also track [REFERENCES.md](../REFERENCES.md)
