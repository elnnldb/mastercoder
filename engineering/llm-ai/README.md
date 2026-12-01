# LLM / AI engineering — hardcore **systems around models** (Rust)

Become expert at **engineering around LLMs** in Rust: model vs system mindset,
token/context budgets, chat message schemas, prompt templates, structured JSON
output validation, tool-calling contracts + allowlists, RAG chunk/overlap +
retrieve/rank sketches, embeddings interfaces, agent plan→act→observe loops,
memory scratchpads, golden eval harnesses, **defensive** input/output safety
filters (PII + injection heuristics), cost/latency budgets, GenAI trace spans,
model routing/fallback, and prompt versioning/canary — all **host-testable**
with fixtures/mocks (`cargo test --workspace --lib`).

> Real inference (llama.cpp / vLLM / OpenAI-compatible APIs) is an industry
> follow-on — **labs never require GPU training or downloading huge models**.

## Safety

**DEFENSE ONLY.** Teach prompt-injection *defense* (input/output filters, tool
allowlists). This track never includes jailbreak cookbooks or how to bypass
safety systems.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/engineering/llm-ai
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [LLM/AI mindset](./00-llm-ai-mindset/) | Model vs system; eval culture |
| 01 | [Tokens / context](./01-tokens-context-window/) | Count estimate + truncate budget |
| 02 | [Chat message schema](./02-chat-message-schema/) | Roles + conversation validate |
| 03 | [Prompt templates](./03-prompt-templates-vars/) | Mustache render + missing-var fail |
| 04 | [Structured output](./04-structured-output-json-schema/) | JSON Schema-like validate |
| 05 | [Tool calling](./05-tool-calling-contract/) | Args schema + allowlist |
| 06 | [RAG chunking](./06-rag-chunking/) | Fixed + overlap window |
| 07 | [RAG retrieve/rank](./07-rag-retrieve-rank-sketch/) | Cosine + top-k |
| 08 | [Embeddings interface](./08-embeddings-interface/) | Request/response + dim check |
| 09 | [Agents planner](./09-agents-planner-loop/) | Plan→act→observe + max steps |
| 10 | [Memory scratchpad](./10-memory-scratchpad/) | Short-term + compress sketch |
| 11 | [Eval golden set](./11-eval-golden-set/) | Contains + regex gates |
| 12 | [Safety input](./12-safety-input-filters/) | PII redact + injection defense |
| 13 | [Safety output](./13-safety-output-filters/) | Toxicity/PII egress |
| 14 | [Cost / latency](./14-cost-latency-budgets/) | Token cost + timeout abort |
| 15 | [Observability](./15-observability-trace-spans/) | GenAI spans + redact |
| 16 | [Model routing](./16-model-routing-fallback/) | Error/timeout fallback |
| 17 | [Prompt versioning](./17-delivery-prompt-versioning/) | SemVer + canary % |

## Capstones

See [`projects/`](./projects/).

## Rules

- Rust only; host-testable sketches — fixtures/mocks, no GPU training.
- Complete reference labs — blank & rebuild yourself (LTHW).
- Safety: defense filters/allowlists only — no jailbreak or bypass content.
- Industry APIs (OpenAI/Anthropic) are vocabulary — not product lock-in.
