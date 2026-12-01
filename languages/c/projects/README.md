# Capstones

Scaffold these after the module floor they depend on. Each should be a small C
project under this folder with its own tests (standalone Makefile or CMakeLists —
not wired into `make test` by default).

| Project | Proves | Depends |
|---------|--------|---------|
| [`mini-shell`](./mini-shell/BRIEF.md) | Parsing, process control, errors | 02, 04, 06, 13 |
| [`arena-allocator`](./arena-allocator/BRIEF.md) | Region alloc, reset, ownership | 01, 05, 09 |
| [`thread-pool`](./thread-pool/BRIEF.md) | Pthreads queue + shutdown | 08, 14 |
| [`logging-lib`](./logging-lib/BRIEF.md) | Structured log API + levels | 13, 17 |
| [`safe-parser`](./safe-parser/BRIEF.md) | Untrusted binary framing | 02, 09, 16 |
| [`publish-lib`](./publish-lib/BRIEF.md) | Installable library + versioned headers | 15, 17 |

## Definition of expert

Teach checkpoint questions, all labs green, ≥3 capstones with tests — including
**`publish-lib`** or `logging-lib`, plus one concurrency/memory capstone.
