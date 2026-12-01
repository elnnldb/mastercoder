# 13 — Toolchain / delivery

Firmware artifact tags and checksum gates.

## Diagram

```text
  tokenize + tools
       │
       ▼
  model step
       │
       ▼
  parse / act / respond
```

## Labs

- `13-01` — Artifact tag
- `13-02` — Image checksum

```bash
make lab ID=13-01
```

## Checkpoint

1. Tag format?
2. Why refuse mismatched CRC?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (firmware delivery); see security specs above
- See also track [REFERENCES.md](../REFERENCES.md)
