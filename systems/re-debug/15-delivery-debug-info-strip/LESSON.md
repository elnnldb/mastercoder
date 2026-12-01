# 15 — Debug info / strip

Debug info / strip.

## Diagram

```text
  failure symptom
       │
       ▼
  reproduce + capture (log / core / bt)
       │
       ▼
  narrow → fix → regression check
```

## Labs

- `15-01` — Symtab presence
- `15-02` — Build-id note

```bash
make lab ID=15-01
```

## Checkpoint

1. Why strip?
2. Build-id purpose?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** ELF/DWARF split debug; industry strip practice
- See also track [REFERENCES.md](../REFERENCES.md)
