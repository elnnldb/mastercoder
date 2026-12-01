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

## Standards

- **PRIMARY:** Industry practice (ASan / allocator hardening)
- See also track [REFERENCES.md](../REFERENCES.md)
