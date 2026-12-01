# 03 — Canonical Huffman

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

- `03-01` — Code lengths
- `03-02` — Canonical assign

```bash
make lab 03-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What is the compression ratio formula used in this track?
2. Which RFC defines DEFLATE block headers?
3. Why must untrusted inflate have an output cap?

## Standards

- **PRIMARY:** RFC 1951 §3.2.2 (canonical Huffman codes)
- See also track [REFERENCES.md](../REFERENCES.md)
