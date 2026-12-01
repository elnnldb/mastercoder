# Hardcore programmer alignment — SysProg

Not “learn fork.” **Become dangerous with POSIX in production** — process lifecycle,
IPC, portable event loops, concurrency, least privilege, observability, failure modes,
security, and library delivery.

| Hardcore trait | How this track trains it |
|----------------|--------------------------|
| Mental models over APIs | Process tree, FD table, signal delivery, reactor |
| Failure-first design | EINTR, short I/O, FD exhaustion, TOCTOU |
| Ownership discipline | FDs across fork/exec; mmap lifetime; lock scopes |
| Portability | kqueue vs poll; no naked epoll/io_uring |
| Testability | Subprocess harnesses, table-driven contracts |
| Delivery | Semver of C libs, manpage sketch, ABI hygiene |
| Security | Path jail, credential wipe, race windows |

## Non-goals

- Full container runtime implementation
- Real Linux capability dropping on macOS (sketch + mental model only)
- io_uring / Linux AIO (sketch contrast only; use poll/nonblock)
- Kernel exploitation or sandbox bypass
