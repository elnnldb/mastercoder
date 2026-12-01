# Hardcore programmer alignment

Not “learn Perl syntax.” **Become dangerous with Perl in production** — context, refs, regex, safe I/O, modules, IPC, architecture, taint, and delivery.

## Learn-The-Hard-Way

```
READ LESSON → RUN prove (green) → STUDY code → WIPE bodies → REIMPLEMENT blind → TEACH → 48h HARD MODE
```

## How the pieces fit

```
00 basics ──► 01 refs ──► 02 OOP ──► 08 SOLID ──► 09 patterns
   │              │
03 regex     04 I/O ──► 13 security (taint / path jail)
   │              │
05 modules   06 errors ──► 11 production
   │              │
07 processes/IPC  │
                  ▼
        12 CPAN ◄──► 14 library delivery
                  │
               10 XP
```

| Concern | Modules | Expert bar |
|---------|---------|------------|
| Context & scalars | 00 | wantarray / defined-or without docs |
| Refs & data | 01 | Deep structures; no accidental flatten |
| OOP | 02 | bless + composition deliberate |
| Regex | 03 | Named captures; QR; /x readability |
| I/O | 04 | 3-arg open; atomic write; flock |
| Modules | 05 | Exporter discipline; versions |
| Errors | 06 | eval + Carp; structured log |
| Processes | 07 | fork/wait; safe pipe IPC |
| SOLID / patterns | 08–09 | Ports; middleware |
| XP | 10 | Fakes over mocks; prove |
| **Production** | **11** | Retry; partial settle |
| **Toolchain** | **12** | Semver; META sketch |
| **Security** | **13** | Taint; path jail |
| **Delivery** | **14** | API surface; deprecations |

## Capstones

See `projects/` — `mini-cli` · `log-kit` · `safe-io` · `ipc-runner` · `retry-kit` · `dist-package`
