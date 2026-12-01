# Standards & references — LLM / AI engineering

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-llm-ai-mindset` | NIST AI RMF (high-level); eval culture | Model vs system |
| `01-tokens-context-window` | Industry tokenizer practice (BPE concepts) | Estimate + budget (no vocab download) |
| `02-chat-message-schema` | **OpenAI Chat Completions / Anthropic Messages** concepts | Roles vocabulary |
| `03-prompt-templates-vars` | Mustache / template industry practice | Render + fail closed |
| `04-structured-output-json-schema` | **JSON Schema** | Type + required gates |
| `05-tool-calling-contract` | OpenAI/Anthropic tool/function calling concepts; OWASP LLM Top 10 (tools) | Schema + allowlist |
| `06-rag-chunking` | RAG industry practice (chunk/overlap) | Sliding window |
| `07-rag-retrieve-rank-sketch` | Dense retrieval / cosine similarity (industry) | Toy vectors |
| `08-embeddings-interface` | Embedding API shapes (industry) | Request/response + dim |
| `09-agents-planner-loop` | ReAct / plan-act-observe (industry pattern) | FSM + max steps |
| `10-memory-scratchpad` | Conversation memory / summarization practice | Buffer + compress |
| `11-eval-golden-set` | Eval harness / golden sets (industry) | Contains + pattern |
| `12-safety-input-filters` | **OWASP LLM Top 10** (prompt injection — defensive map); NIST AI RMF | PII + injection **defense** |
| `13-safety-output-filters` | OWASP LLM Top 10 (sensitive info disclosure — defensive) | Egress gates |
| `14-cost-latency-budgets` | SRE latency/error budgets applied to LLM calls | Cost micros + timeout |
| `15-observability-trace-spans` | **OpenTelemetry GenAI semantic conventions** (industry) | Span fields + redact |
| `16-model-routing-fallback` | Multi-model routing / failover (industry) | Error + timeout |
| `17-delivery-prompt-versioning` | SemVer + progressive delivery / canary (industry) | Prompt registry |

Primary anchors:

- **[OpenAI API](https://platform.openai.com/docs/api-reference)** — chat/completions & tool calling concepts (vocabulary)
- **[Anthropic Messages API](https://docs.anthropic.com/en/api/messages)** — message/tool concepts (vocabulary)
- **[JSON Schema](https://json-schema.org/)** — structured output contracts
- **[OpenTelemetry GenAI semantic conventions](https://opentelemetry.io/docs/specs/semconv/gen-ai/)** — span attribute vocabulary
- **[OWASP Top 10 for LLM Applications](https://owasp.org/www-project-top-10-for-large-language-model-applications/)** — high-level **defensive** threat map
- **[NIST AI Risk Management Framework](https://www.nist.gov/itl/ai-risk-management-framework)** — high-level governance vocabulary
- **RAG industry practice** — chunking, dense retrieval, rerank (papers/systems as citations; labs use sketches)

Inference follow-ons (not required for labs): llama.cpp, vLLM, OpenAI-compatible HTTP APIs.
