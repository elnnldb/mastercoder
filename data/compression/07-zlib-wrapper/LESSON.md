# 07 — zlib wrapper

## Mental model

```
Compressors trade CPU + memory for fewer bits; wrappers add integrity + metadata.
```

## Rules that matter

1. Measure ratio and CPU before claiming a win.
2. Cite the RFC section when parsing wire bytes.
3. Cap expansion on untrusted input.

## Diagram

```text
  input symbols
       │ model (freq / dict / matches)
       ▼
  entropy / LZ coder ──► compact bitstream
       │
       ▼
  decoder reconstructs (lossless sketch)
```

## Labs

- `07-01` — CMF/FLG parse
- `07-02` — Adler-32

```bash
make lab 07-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What is the compression ratio formula used in this track?
2. Which RFC defines DEFLATE block headers?
3. Why must untrusted inflate have an output cap?

## Standards

- **PRIMARY:** RFC 1950 (ZLIB)
- See also track [REFERENCES.md](../REFERENCES.md)
