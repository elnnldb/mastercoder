# 11 — Streaming inflate sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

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
  producer ──► log / queue ──► consumers
                  │
                  ├── at-most / at-least / exactly-once sketch
                  └── retention / offset commit
```

## Labs

- `11-01` — Chunk pump
- `11-02` — Need-input state

```bash
make lab 11-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What is the compression ratio formula used in this track?
2. Which RFC defines DEFLATE block headers?
3. Why must untrusted inflate have an output cap?

## Standards

- **PRIMARY:** RFC 1951 streaming inflate (industry practice)
- See also track [REFERENCES.md](../REFERENCES.md)
