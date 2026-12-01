# Start here

Goal: **hardcore mastery** of **LLM / AI engineering** — systems around models
(prompts, tools, RAG interfaces, eval, safety gates, budgets, tracing, routing),
learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable without GPUs or huge model downloads**. Real
inference stacks (llama.cpp, vLLM, OpenAI-compatible APIs) are industry
references — labs use fixtures/mocks.

**Safety:** prompt-injection *defense* only — never jailbreak cookbooks.

## Session 1

```bash
cd mastercoder/engineering/llm-ai
make lab 00-01
# or: cargo test -p m00_llm_ai_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-llm-ai-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → tokens → messages → templates → JSON schema
05–09   tools → RAG chunk → retrieve → embeddings → agents
10–14   memory → eval → input safety → output safety → cost/latency
15–17   traces → routing/fallback → prompt versioning/canary
projects/  proof
```

## Next action

Open `00-llm-ai-mindset/src/lab_00_01_model_vs_system.rs`, run `make lab 00-01`, blank and rebuild.
