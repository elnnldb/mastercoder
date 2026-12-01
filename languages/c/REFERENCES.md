# C — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| 00–07 Language core | [ISO/IEC 9899:2011](https://www.iso.org/standard/57853.html) (C11); [ISO/IEC 9899:2018](https://www.iso.org/standard/74528.html) (C17/C18) | C17 is C11 + defect reports; prefer freestanding vs hosted distinctions |
| 01–05 Memory / UB | C11/C17 § Undefined behavior; [CERT C Coding Standard](https://wiki.sei.cmu.edu/confluence/display/c/SEI+CERT+C+Coding+Standard) | INT, MEM, ARR, EXP rules |
| 06 File I/O | C standard library `<stdio.h>`; [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) `open`/`read`/`write` | ISO C vs OS APIs |
| 08 pthreads | [POSIX.1-2017 Threads](https://pubs.opengroup.org/onlinepubs/9699919799/basedefs/pthread.h.html) | Not part of ISO C |
| 09 UB | C11 Annex J (common); CERT C | Diagnose with sanitizers; UB is not “implementation-defined” |
| 15 CMake | [CMake documentation](https://cmake.org/documentation/) | De-facto build standard, not ISO |
| 16 Security | CERT C; [CWE](https://cwe.mitre.org/) top classes for C | Bounds, lifetimes, TOCTOU |
| 18 Signals | POSIX.1 signal concepts; ISO C `signal` | Async-signal-safe function lists are POSIX |
| 19 Sockets | [POSIX sockets](https://pubs.opengroup.org/onlinepubs/9699919799/); [RFC 793](https://www.rfc-editor.org/rfc/rfc793) TCP (classic) | BSD sockets API |
| ABI / calling | Platform ABI docs (SysV AMD64, AAPCS) | Outside ISO C |
| Numeric | [IEEE 754](https://standards.ieee.org/ieee/754/6210/) when IEC 60559 annex applies | Optional in freestanding |

**PRIMARY:** ISO/IEC 9899 (C11 / C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems labs.
