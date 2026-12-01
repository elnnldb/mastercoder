# 00 — Compression mindset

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
  raw bytes
       │
       ▼
  model / entropy code
       │
       ▼
  bitstream
```

## Labs

- `00-01` — Ratio metrics
- `00-02` — Speed/CPU tradeoff sketch

```bash
make lab 00-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What is the compression ratio formula used in this track?
2. Which RFC defines DEFLATE block headers?
3. Why must untrusted inflate have an output cap?

## Standards

- **PRIMARY:** Industry practice (Shannon source coding background)
- See also track [REFERENCES.md](../REFERENCES.md)
