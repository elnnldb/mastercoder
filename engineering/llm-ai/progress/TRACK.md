# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — llm / ai mindset
- [ ] 00-01 Model vs system
- [ ] 00-02 Nondeterminism & eval culture

## 01 — tokens & context window
- [ ] 01-01 Token count estimate
- [ ] 01-02 Truncate with budget

## 02 — chat message schema
- [ ] 02-01 System/user/assistant/tool roles
- [ ] 02-02 Conversation order validate

## 03 — prompt templates & vars
- [ ] 03-01 Mustache-like render
- [ ] 03-02 Missing-var fail

## 04 — structured output / json schema
- [ ] 04-01 Validate model JSON types
- [ ] 04-02 Required fields gate

## 05 — tool-calling contract
- [ ] 05-01 Function name/args schema
- [ ] 05-02 Tool allowlist

## 06 — rag chunking
- [ ] 06-01 Fixed-size chunker
- [ ] 06-02 Overlap window chunker

## 07 — rag retrieve & rank sketch
- [ ] 07-01 Cosine-like score
- [ ] 07-02 Top-k retrieve

## 08 — embeddings interface
- [ ] 08-01 EmbedRequest / Response
- [ ] 08-02 Dimension check

## 09 — agents planner loop
- [ ] 09-01 Plan→act→observe SM
- [ ] 09-02 Max steps abort

## 10 — memory scratchpad
- [ ] 10-01 Short-term turns
- [ ] 10-02 Summarize compress sketch

## 11 — eval golden set
- [ ] 11-01 Expected contains gate
- [ ] 11-02 Regex gate

## 12 — safety input filters
- [ ] 12-01 PII pattern redact
- [ ] 12-02 Injection heuristic defense

## 13 — safety output filters
- [ ] 13-01 Toxicity egress sketch
- [ ] 13-02 PII egress gate

## 14 — cost & latency budgets
- [ ] 14-01 Token cost
- [ ] 14-02 Timeout abort

## 15 — observability trace spans
- [ ] 15-01 Prompt/completion span fields
- [ ] 15-02 Redact span fields

## 16 — model routing & fallback
- [ ] 16-01 Primary→fallback on error
- [ ] 16-02 Fallback on timeout

## 17 — prompt versioning & canary
- [ ] 17-01 Prompt id + semver
- [ ] 17-02 Canary %

## Capstones
- [ ] rag-pipeline-sim
- [ ] tool-router
- [ ] eval-harness
- [ ] safety-filter-chain
- [ ] cost-governor
- [ ] prompt-registry
