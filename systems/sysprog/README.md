# SysProg Master — Unix/Linux system programming (C11)

Become an **expert production systems programmer**: processes, signals, IPC,
portable event loops (kqueue/poll), threads, least privilege, observability,
EINTR/partial I/O, server architectures, testing, production failures, security,
and library delivery. Labs run on **macOS and Linux**.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

## How to use this (learn the hard way)

Labs ship as **complete examples with explanations** — study them, blank them, re-type them blind. Mark TRACK only when you can *teach* the lab.

```bash
cd mastercoder/sysprog
cc --version          # clang or gcc; C11
make lab ID=00-01     # one lab
make test             # all labs
```

## Curriculum map

### A — Process & IPC floor

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Processes / fork-exec](./00-processes-fork-exec/) | fork, wait, exec, exit status |
| 01 | [Signals & handlers](./01-signals-handlers/) | sigaction, async-signal-safety, masks |
| 02 | [Pipes & FIFO](./02-pipes-fifo/) | Anonymous pipes, named FIFOs |
| 03 | [Unix sockets](./03-unix-sockets/) | AF_UNIX stream client/server |
| 04 | [Shared memory / mmap](./04-shared-memory-mmap/) | MAP_ANON, file-backed mmap |

### B — I/O multiplexing & concurrency

| # | Module | Outcome |
|---|--------|---------|
| 05 | [File I/O / nonblock](./05-file-io-aio-sketch/) | Blocking vs nonblock; poll/select |
| 06 | [Portable reactor](./06-epoll-kqueue-portable/) | kqueue (macOS) or poll fallback |
| 07 | [Threads & sync](./07-threads-sync/) | Mutex, condvar, atomics |

### C — Privilege, containers, observability (sketches)

| # | Module | Outcome |
|---|--------|---------|
| 08 | [Capabilities / sandbox](./08-capabilities-sandbox-sketch/) | Least-privilege mental model |
| 09 | [Namespaces / cgroups](./09-containers-ns-cgroups-sketch/) | Conceptual + simple parsers |
| 10 | [Observability](./10-observability-procfs-sketch/) | procfs or macOS-safe alternatives |

### D — Correctness, architecture, production

| # | Module | Outcome |
|---|--------|---------|
| 11 | [EINTR & partial I/O](./11-errors-eintr-partial/) | Restart loops, short writes |
| 12 | [Server architectures](./12-architecture-servers/) | Thread-per-conn vs event loop |
| 13 | [XP & testing](./13-xp-testing/) | Table-driven + subprocess harness |
| 14 | [Production issues](./14-production-issues/) | Graceful shutdown, backpressure, FD limits |
| 15 | [Security](./15-security/) | TOCTOU, path jail, credential wipe |
| 16 | [Delivery](./16-delivery/) | Manpage sketch, semver of libs |

## Capstones

See [`projects/`](./projects/): `mini-supervisor` · `unix-echo` · `portable-reactor` · `shm-ring` · `secure-tempfile` · `syslib-semver`

## Rules

- Prefer portable POSIX; Linux-only APIs behind `#ifdef __linux__` with poll/kqueue fallbacks.
- Every fork has a wait path; every FD has a close path; every lock has an unlock path.
- Signal handlers: only async-signal-safe calls (or self-pipe / `sig_atomic_t` flag).
- Partial `read`/`write` and `EINTR` are normal — loop until done or real error.
- Why > trivia. Failure modes first.
