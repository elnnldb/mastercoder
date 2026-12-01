# Capstones

Scaffold these after the module floor they depend on. Each should be a small C
project under this folder with its own tests (standalone Makefile —
not wired into `make test` by default).

| Project | Proves | Depends |
|---------|--------|---------|
| [`mini-supervisor`](./mini-supervisor/BRIEF.md) | Supervise N children; restart on crash with backoff | 00, 01, 14 |
| [`unix-echo`](./unix-echo/BRIEF.md) | AF_UNIX echo with backlog + graceful SIGTERM | 03, 06, 14 |
| [`portable-reactor`](./portable-reactor/BRIEF.md) | Tiny library: add_fd / add_timer / run once; kqueue or poll | 05, 06, 16 |
| [`shm-ring`](./shm-ring/BRIEF.md) | SPSC ring over MAP_ANON shared between parent/child | 04, 07, 11 |
| [`secure-tempfile`](./secure-tempfile/BRIEF.md) | Create temp under jail dir; O_CLOEXEC; wipe secrets | 15, 08 |
| [`syslib-semver`](./syslib-semver/BRIEF.md) | Versioned header + manpage SYNOPSIS for a tiny API | 16, 13 |

## Definition of expert

Teach checkpoint questions, all labs green, ≥3 capstones with tests — including
**`portable-reactor`** or `syslib-semver`, plus one IPC/process capstone.
