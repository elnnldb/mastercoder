# Capstone projects

Briefs only — you write the code. Host-testable LLM **systems** engineering
(fixtures/mocks; no GPU training). **Defense-only** safety — no jailbreaks.

| Project | Goal |
|---------|------|
| [rag-pipeline-sim](./rag-pipeline-sim/) | Chunk → embed mock → cosine top-k → answer fixture |
| [tool-router](./tool-router/) | Parse tool call → schema validate → allowlist → dispatch mock |
| [eval-harness](./eval-harness/) | Golden set runner with contains + pattern gates + report |
| [safety-filter-chain](./safety-filter-chain/) | Input PII/injection → model mock → output toxicity/PII |
| [cost-governor](./cost-governor/) | Token cost estimate + latency deadline abort |
| [prompt-registry](./prompt-registry/) | Prompt id/semver store + canary % picker |
