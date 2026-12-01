# Systems

Low-level systems programming, binaries, compute, and debug/RE (mostly portable C11).

| Track | Focus | Start |
|-------|-------|-------|
| [`embedded/`](./embedded/) | MMIO → IRQ → OTA → clock/RTC/reset/ground via host-sim HAL | [START_HERE](./embedded/START_HERE.md) |
| [`sysprog/`](./sysprog/) | fork → IPC → portable reactor | [START_HERE](./sysprog/START_HERE.md) |
| [`unix-programming/`](./unix-programming/) | APUE classic: FD/I/O/stat/dirs/fcntl/rlimit (portable C11) | [START_HERE](./unix-programming/START_HERE.md) |
| [`assembly/`](./assembly/) | AArch64 + C harness → ABI delivery | [START_HERE](./assembly/START_HERE.md) |
| [`binary/`](./binary/) | Bitwise → ELF/PE/Mach-O → parsers | [START_HERE](./binary/START_HERE.md) |
| [`compute/`](./compute/) | Latency → caches → SIMD → GPU host sims | [START_HERE](./compute/START_HERE.md) |
| [`re-debug/`](./re-debug/) | Debugger model → toy RE → safe scope | [START_HERE](./re-debug/START_HERE.md) |
| [`containers-k8s/`](./containers-k8s/) | OCI → PodSpec → Services → NetPol → HPA/RBAC (host-testable) | [START_HERE](./containers-k8s/START_HERE.md) |
| [`docker/`](./docker/) | Dockerfile/cache → tag/digest → Compose → non-root gates (no live daemon) | [START_HERE](./docker/START_HERE.md) |
| [`memory-management/`](./memory-management/) | Arena/slab/UAF tags/OOM gates (SOLID) | [START_HERE](./memory-management/START_HERE.md) |
| [`thread-safety/`](./thread-safety/) | Deadlock/atomics/MPMC/ABA (SOLID) | [START_HERE](./thread-safety/START_HERE.md) |
| [`windows-sysprog/`](./windows-sysprog/) | Win32 HANDLE/path/ACL/job/PE host sketches | [START_HERE](./windows-sysprog/START_HERE.md) |

Hub: [`../README.md`](../README.md)
| [`runtime-debug/`](./runtime-debug/) | PID attach / Valgrind / dumps / stacktraces (SOLID) | [START_HERE](./runtime-debug/START_HERE.md) |
