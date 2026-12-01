# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## System programming

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-processes-fork-exec` | [POSIX.1-2017 / IEEE Std 1003.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) (`fork`, `exec`) | Process model |
| `01-signals-handlers` | POSIX.1 signals (`sigaction`, async-signal-safe) | Handler constraints |
| `02-pipes-fifo` | POSIX.1 pipes / FIFOs | Byte streams between processes |
| `03-unix-sockets` | POSIX.1 / BSD sockets (`AF_UNIX`) | Local IPC sockets |
| `04-shared-memory-mmap` | POSIX.1 `mmap` / shm | Shared mappings |
| `05-file-io-aio-sketch` | POSIX.1 I/O; POSIX AIO; Linux `io_uring` (kernel docs) | Sync vs async I/O |
| `06-epoll-kqueue-portable` | Linux `epoll(7)`; BSD `kqueue`; portable poll/select in POSIX.1 | Event demux |
| `07-threads-sync` | POSIX.1 threads (pthreads); memory model in C11/C++11 | Mutexes / atomics |
| `08-capabilities-sandbox-sketch` | Linux capabilities (`capabilities(7)`); seccomp (kernel) | Least privilege sketches |
| `09-containers-ns-cgroups-sketch` | Linux namespaces/cgroups; [OCI Runtime Spec](https://github.com/opencontainers/runtime-spec) | Isolation building blocks |
| `10-observability-procfs-sketch` | Linux `proc(5)`; industry metrics practice | procfs sketches |
| `11-errors-eintr-partial` | POSIX.1 error model (`EINTR`, short reads/writes) | Partial I/O discipline |
| `12-architecture-servers` | Industry practice (prefork/evented servers); POSIX sockets | Server process architecture |
| `13-xp-testing` | Industry practice (syscall fakes / integration) | Test harnesses |
| `14-production-issues` | Industry practice (fd leaks, thundering herd) | Ops failure modes |
| `15-security` | POSIX privileges; Linux LSM docs; industry hardening | OS security controls |
| `16-delivery` | Industry practice (packaging; systemd unit docs on Linux) | Ship system services |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
