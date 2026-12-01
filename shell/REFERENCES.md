# Shell (Bash / POSIX) — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| 00–03 POSIX core | [POSIX.1-2017 Shell Command Language](https://pubs.opengroup.org/onlinepubs/9699919799/utilities/V3_chap02.html) (XCU Ch. 2) | Portable scripting baseline |
| 01 Quoting / expansion | POSIX XCU Ch. 2 — Token Recognition, Word Expansions | Field splitting, pathname expansion |
| 04 Arrays (Bash) | [Bash Reference Manual](https://www.gnu.org/software/bash/manual/) | Bash arrays are **not** POSIX |
| 05 Pipelines / redirection | POSIX XCU Ch. 2; Bash manual — Redirections | `pipefail` is Bash |
| 06 Jobs | POSIX job control; Bash Job Control chapter | |
| 07 Text tools | POSIX utilities: `sed`, `awk`, `grep`, `find`, `xargs` | Prefer POSIX flags in portable scripts |
| 08 `set -euo pipefail` | Bash manual — The Set Builtin; POSIX `set` | Strict mode is convention + Bash extensions |
| 11 Production ops | [Filesystem Hierarchy Standard](https://refspecs.linuxfoundation.org/FHS_3.0/fhs/index.html) (when on Linux) | Layout conventions |
| 12 Security | Avoid `eval`; quote expansions; [CWE](https://cwe.mitre.org/) command injection | ShellCheck as lint aid |
| 13 Packaging | Distribution packaging guides; [ShellCheck](https://www.shellcheck.net/) | Not a single ISO for “shell packages” |
| Track-wide | POSIX.1 utilities volume + Bash manual | Write POSIX first; document Bashisms |

**PRIMARY:** [POSIX.1 Shell Command Language](https://pubs.opengroup.org/onlinepubs/9699919799/utilities/V3_chap02.html) + [Bash Reference Manual](https://www.gnu.org/software/bash/manual/).
