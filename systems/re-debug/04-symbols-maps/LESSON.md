# 04 — Symbols / maps

Symbols / maps.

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

- `04-01` — Symbol lookup
- `04-02` — Maps parse

```bash
make lab ID=04-01
```

## Checkpoint

1. Nearest symbol?
2. Maps line fields?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** System V ELF symbol table; linker maps (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
