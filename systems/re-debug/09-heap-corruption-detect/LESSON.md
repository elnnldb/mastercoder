# 09 — Heap corruption detect

Heap corruption detect.

## Diagram

```text
  technique (ATT&CK)
       │
       ├── emulate (authorized)
       └── map detections / gaps
              │
              ▼
         control improvement
```

## Labs

- `09-01` — Heap canary detect
- `09-02` — Double-free detect

```bash
make lab ID=09-01
```

## Checkpoint

1. Canary role?
2. Double-free detect?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (ASan / allocator hardening)
- See also track [REFERENCES.md](../REFERENCES.md)
