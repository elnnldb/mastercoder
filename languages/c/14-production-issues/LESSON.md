# 14 — Production Issues

Batch jobs fail partially. Remotes flake. Retries without budgets amplify outages.

## Labs

- `14-01` — Partial failure batch
- `14-02` — Retry + backoff budget

## Checkpoint

1. When should a batch return multi-status vs fail-fast?
2. Why add jitter to backoff?
3. What is a retry budget?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
