> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 17 — GraphQL over HTTP sketch

## Mental model

GraphQL queries are HTTP POSTs with a document + variables. Hardcore gates: depth/complexity caps and operation allowlists — not a full GraphQL engine.

## Diagram

```text
  POST /graphql
  { query, variables, operationName }
       │
       ▼
  parse → depth/complexity caps → allowlist op → execute stub
```

## Labs

- `17-01` — see lab source
- `17-02` — see lab source

```bash
make lab ID=17-01
```

## Common Mistakes

Treating the sketch as production-ready; skipping bounds/caps; DIY kernel/crypto.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile input?
3. How does this connect to adjacent modules?
4. Why is FIDELITY labeled?

## Production depth

Ship only with named failure modes, bounded buffers, and measurable gates.

## Standards

- **PRIMARY:** GraphQL over HTTP (graphql.org); GraphQL spec (query document)
- See also track [REFERENCES.md](../REFERENCES.md)
