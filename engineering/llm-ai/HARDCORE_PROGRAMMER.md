# Hardcore programmer alignment — LLM / AI engineering

Not “chat with a demo UI.” **Own the system around the model** — tokens/budgets,
message schemas, prompt templates, structured outputs, tool contracts,
RAG chunk/retrieve sketches, embeddings interfaces, agent loops, memory,
golden evals, safety filters, cost/latency, GenAI traces, routing, prompt
versioning.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| Token estimate + truncate | Full BPE / SentencePiece vocab download |
| Message roles + order validate | Live provider SDKs |
| Mustache template + fail on missing | Full Jinja / LangChain template engines |
| JSON Schema-like type/required | Full draft-2020-12 validator |
| Tool args schema + allowlist | MCP servers / remote tool runtimes |
| Chunk overlap + cosine top-k | Production vector DBs |
| Fixture EmbedRequest/Response | Real embedding model inference |
| Plan→act→observe + max steps | Multi-agent frameworks |
| Golden contains / regex gates | Full LLM-as-judge pipelines |
| PII redact + injection heuristic **defense** | Jailbreak / bypass recipes (**forbidden**) |
| Cost micros + deadline abort | Vendor billing APIs |
| GenAI span fields + redact | Full OTel collector pipelines |
| Primary→fallback routing | Multi-region model meshes |
| Prompt SemVer + canary % | Full feature-flag platforms |

## How the pieces fit

```
00 Mindset ──► 01 Tokens ──► 02 Messages ──► 03 Templates ──► 04 JSON schema
        │
        └──── 05 Tools ──► 06 Chunk ──► 07 Retrieve ──► 08 Embed ──► 09 Agents
                              │
         10 Memory ──► 11 Eval ──► 12 Input safety ──► 13 Output safety ──► 14 Cost
                              │
         15 Traces ──► 16 Routing ──► 17 Prompt versioning
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Mindset / eval | 00, 11 | System > model; fixtures beat vibes |
| Context | 01, 10 | Budget + compress |
| Contracts | 02–05 | Roles, templates, JSON, tools |
| RAG | 06–08 | Chunk, score, embed interface |
| Agents | 09 | FSM + max steps |
| Safety | 12–13 | Fail-closed filters (defense only) |
| Ops | 14–17 | Cost, traces, fallback, canary |

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).
