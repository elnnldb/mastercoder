# 01 — Assert / breadcrumbs

Assert / breadcrumbs.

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

- `01-01` — Assert preconditions
- `01-02` — Breadcrumb ring

```bash
make lab ID=01-01
```

## Checkpoint

1. Preconditions vs post?
2. Ring buffer use?

## Standards

- **PRIMARY:** ISO/IEC 9899 assert; industry logging practice
- See also track [REFERENCES.md](../REFERENCES.md)
