# 03 — Structs & Unions

Structs group fields with defined layout (plus padding). Unions overlay storage.
Tagged unions are how C encodes sum types.

## Mental model

```
struct { char c; int i; }  →  often 8 bytes (3 pad + 4 int) on 32/64-bit ABIs
union  { int i; float f; } →  sizeof == max member (with alignment)
tagged: enum kind + union payload
```

## Rules that matter

1. Never assume no padding — use `sizeof` / `offsetof`.
2. Reading a union member other than the last-stored one is implementation-defined
   for type-punning; prefer `memcpy` for portable punning (module 09).
3. Opaque structs in headers hide layout (module 11 / 17).


## Diagram

```text
struct: fields laid out in order (+ padding)
  ┌────┬────┬────┐
  │ a  │pad │ b  │
  └────┴────┴────┘
union: overlapping storage
  ┌──────────┐
  │  same    │  ← only one active member
  └──────────┘
```

## Labs

- `03-01` — Struct layout & packing awareness
- `03-02` — Tagged unions

```bash
make lab ID=03-01
```

## Checkpoint

1. Why might `sizeof(struct { char; int; })` be 8?
2. How do you encode an optional int in C?
3. When is `#pragma pack` a trap?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
