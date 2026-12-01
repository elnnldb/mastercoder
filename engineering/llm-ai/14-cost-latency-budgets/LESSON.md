# 14 — Cost & latency budgets

Host-testable LLM **systems** engineering (fixtures/mocks; no GPU training).
**Safety:** defense filters/allowlists only — no jailbreak cookbooks.

## Mental model

Cost & latency budgets.

## Diagram

```text
  register < L1 < L2 < L3 < DRAM < SSD < net
     ~1ns    ~ns   ~10ns ~40ns  ~100ns  ~µs   ~ms
```

## Labs

- `14-01` — Token cost (`lab_14_01_token_cost`)
- `14-02` — Timeout abort (`lab_14_02_timeout_abort`)

```bash
make lab 14-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep ethics (defense-only safety; no bypass recipes)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- See track [REFERENCES.md](../REFERENCES.md)
