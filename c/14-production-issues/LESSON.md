# 14 — Production Issues

Batch jobs fail partially. Remotes flake. Retries without budgets amplify outages.

## Labs

- `14-01` — Partial failure batch
- `14-02` — Retry + backoff budget

## Checkpoint

1. When should a batch return multi-status vs fail-fast?
2. Why add jitter to backoff?
3. What is a retry budget?
