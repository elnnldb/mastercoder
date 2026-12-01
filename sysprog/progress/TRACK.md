# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — Processes / fork-exec
- [ ] 00-01 Fork + waitpid status
- [ ] 00-02 Exec + argv rebuild

## 01 — Signals & handlers
- [ ] 01-01 sigaction + mask
- [ ] 01-02 Self-pipe / flag shutdown

## 02 — Pipes & FIFO
- [ ] 02-01 Anonymous pipe duplex sketch
- [ ] 02-02 Named FIFO round-trip

## 03 — Unix sockets
- [ ] 03-01 AF_UNIX echo server
- [ ] 03-02 Abstract vs pathname notes

## 04 — Shared memory / mmap
- [ ] 04-01 Anonymous mmap share
- [ ] 04-02 File-backed mmap R/W

## 05 — File I/O / nonblock
- [ ] 05-01 Nonblocking read loop
- [ ] 05-02 poll readiness

## 06 — Portable reactor
- [ ] 06-01 Reactor register/wait
- [ ] 06-02 Timer + FD wake

## 07 — Threads & sync
- [ ] 07-01 Mutex counter
- [ ] 07-02 Condvar queue

## 08 — Capabilities / sandbox
- [ ] 08-01 Privilege drop checklist
- [ ] 08-02 FD close-on-exec audit

## 09 — Namespaces / cgroups
- [ ] 09-01 cgroup-ish key parse
- [ ] 09-02 ns type map

## 10 — Observability
- [ ] 10-01 rusage / self stats
- [ ] 10-02 Portable process info

## 11 — EINTR & partial I/O
- [ ] 11-01 read_full / write_full
- [ ] 11-02 EINTR restart wrapper

## 12 — Server architectures
- [ ] 12-01 Thread-per-conn sketch
- [ ] 12-02 Event-loop dispatch

## 13 — XP & testing
- [ ] 13-01 Table-driven status codes
- [ ] 13-02 Subprocess lab harness

## 14 — Production issues
- [ ] 14-01 Graceful shutdown flag
- [ ] 14-02 Bounded backlog / FD budget

## 15 — Security
- [ ] 15-01 Path jail resolve
- [ ] 15-02 Credential wipe

## 16 — Delivery
- [ ] 16-01 Semver compare
- [ ] 16-02 Manpage SYNOPSIS parse

## Capstones
- [ ] mini-supervisor
- [ ] unix-echo
- [ ] portable-reactor
- [ ] shm-ring
- [ ] secure-tempfile
- [ ] syslib-semver
