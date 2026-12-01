# 14 — Zip-bomb awareness (defensive)

## Mental model

```
Compressors trade CPU + memory for fewer bits; wrappers add integrity + metadata.
```

## Rules that matter

1. Never create bombs — only refuse expansion.
2. Enforce absolute max_out and max ratio.
3. Fail closed on untrusted streams.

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

- `14-01` — Max output cap
- `14-02` — Ratio guard

```bash
make lab 14-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What is the compression ratio formula used in this track?
2. Which RFC defines DEFLATE block headers?
3. Why must untrusted inflate have an output cap?

## Standards

- **PRIMARY:** Industry defensive practice; OWASP file upload guidance
- See also track [REFERENCES.md](../REFERENCES.md)
