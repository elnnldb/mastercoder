# 03 — File formats / TLV

TLV (Type-Length-Value) shows up in TLS extensions, BER, config blobs, and firmware metadata. Truncated length fields are a favorite DoS: a parser that trusts `L` without checking remaining bytes walks off the buffer and either crashes or accepts garbage as nested config.

## Mental model

Every record is `T | L | V[L]`. Bounds check `i + 2 + L ≤ n` before touching `V`. Nesting is the same walk on a sub-slice.

## Diagram

```text
  Flat stream:
  | T | L | V……… | T | L | V… | …
    ↑   ↑   ↑
   type len payload of L bytes

  Walk:
    i = 0
    while i+2 ≤ n:
      t,l = p[i], p[i+1]
      if i+2+l > n → FAIL (truncated)
      handle(t, V)
      i += 2+l
    require i == n

  Nested (type 0xFF = container):
  | FF | L=5 | 01 | 03 | AA BB CC |
               └──── recurse on these 5 bytes ────┘
```

## Labs

- `03-01` — Flat TLV walk + sum by type (`lab_03_01_tlv_walk.c`)
- `03-02` — Nested container find (`lab_03_02_nested_tlv.c`)

```bash
make lab ID=03-01
```

Fail closed on truncation. Recurse only into declared container types with the child length as the new `n`.

## Common mistakes

Advancing by `L` without the 2-byte header; accepting leftover trailing bytes; recursing without shrinking `n`; treating `L` as signed.

## Checkpoint

1. What fails first on a truncated TLV (length claims more bytes than remain)?
2. How does nesting recurse without re-parsing the outer header?
3. Why must the walk require `i == n` at the end, not merely `i ≤ n`?
4. If type `0xFF` is a container, when do you descend vs treat as opaque?
5. What is the minimum bytes needed to read one TLV header safely?

## Standards

- **PRIMARY:** ITU-T X.690 (ASN.1 BER/DER TLV)
- See also track [REFERENCES.md](../REFERENCES.md)
