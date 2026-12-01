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

## Standards

- **PRIMARY:** Industry practice (firmware delivery); see security specs above
- See also track [REFERENCES.md](../REFERENCES.md)
