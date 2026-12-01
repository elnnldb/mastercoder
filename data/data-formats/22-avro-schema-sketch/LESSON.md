> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.


# 22 — Avro schema sketch

Avro separates **writer schema** from **bytes**. Hardcore systems parse JSON schemas, fingerprint them for registry identity, and reason about reader/writer compatibility before touching binary payloads.

## Mental model

**Schema JSON** declares record fields. **Fingerprint** is a stable digest of the canonical schema string used as a registry key. Binary encoding is out of scope here — schema IR first.

## Diagram

```text
  schema JSON ──parse──► Record { name, fields[] }
                              │
                              ▼
                         fingerprint (sha-ish sketch)
                              │
                              ▼
                      schema registry id map

  Reader vs writer: required fields ⊆ writer fields (see data-systems evolution)
```

## Labs

- `22-01` — Parse record schema fields from a minimal JSON-like IR
- `22-02` — Schema fingerprint (stable hex)

```bash
./scripts/run-lab.sh 22-01
```

## Common Mistakes

Fingerprinting pretty-printed JSON (unstable); skipping type names; treating binary decode as schema-free.

## Checkpoint

1. Why fingerprint schemas for registries?
2. What breaks if whitespace affects the fingerprint?
3. How do required fields constrain reader/writer pairs?
4. Why is schema IR ahead of binary codec in this track?

## Standards

- **PRIMARY:** Apache Avro specification (schema JSON)
- See also track [REFERENCES.md](../REFERENCES.md)
