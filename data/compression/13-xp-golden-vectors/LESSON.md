# 13 — XP golden vectors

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
  local TRS ──► parent ──► … ──► world matrix
  v_world = M_world * v_local
```

## Labs

- `13-01` — Table vectors
- `13-02` — Mutate detect

```bash
make lab 13-01
```

## Lab protocol

Study, run green, blank, rebuild. See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. What is the compression ratio formula used in this track?
2. Which RFC defines DEFLATE block headers?
3. Why must untrusted inflate have an output cap?

## Standards

- **PRIMARY:** Industry practice (golden vectors / characterization)
- See also track [REFERENCES.md](../REFERENCES.md)
