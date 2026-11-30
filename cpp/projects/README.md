# Capstones

Scaffold these after the module floor they depend on. Each should be a small CMake/Make project under this folder with its own tests (not required as workspace members).

| Project | Proves | Depends |
|---------|--------|---------|
| [`raii-pool`](./raii-pool/BRIEF.md) | RAII pool + lease | 01, 05 |
| [`thread-safe-queue`](./thread-safe-queue/BRIEF.md) | mutex/CV queue | 07 |
| [`cli-kit`](./cli-kit/BRIEF.md) | args + errors + exit codes | 06, 10, 13 |
| [`domain-kit`](./domain-kit/BRIEF.md) | SOLID + FP domain (no I/O in core) | 09, 11 |
| [`observability-kit`](./observability-kit/BRIEF.md) | error context + redaction | 06, 13, 15 |
| [`publish-lib`](./publish-lib/BRIEF.md) | installable public API | 14, 16 |

## Definition of expert

Teach checkpoint questions, all labs green, ≥3 capstones with tests — including **`publish-lib`** or `domain-kit`, plus one concurrency/RAII capstone.
