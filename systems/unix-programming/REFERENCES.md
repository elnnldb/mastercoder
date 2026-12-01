# Standards & references — Unix programming

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-unix-mindset` | POSIX.1-2017; Stevens APUE concepts | labs |
| `01-fd-open-close` | POSIX.1 open/close | labs |
| `02-read-write-partial` | POSIX.1 read/write; APUE partial I/O | labs |
| `03-lseek-offsets` | POSIX.1 lseek | labs |
| `04-stat-metadata` | POSIX.1 <sys/stat.h> | labs |
| `05-directory-walk` | POSIX.1 opendir/readdir | labs |
| `06-umask-permissions` | POSIX.1 umask; permission bits | labs |
| `07-links-symlink` | POSIX.1 link/symlink/lstat | labs |
| `08-dup2-redirect` | POSIX.1 dup/dup2 | labs |
| `09-fcntl-flags` | POSIX.1 fcntl | labs |
| `10-file-lock-fcntl` | POSIX.1 fcntl locking | labs |
| `11-env-getopt` | POSIX.1 environ; getopt | labs |
| `12-rlimit-resources` | POSIX.1 getrlimit/setrlimit | labs |
| `13-timespec-clock` | POSIX.1 clock_gettime; timespec | labs |
| `14-process-wait-status` | POSIX.1 waitpid; <sys/wait.h> | labs |
| `15-delivery-unix-gate` | Unix service delivery practice | labs |

Primary anchors:

- **POSIX.1-2017** — file I/O, stat, directories, fcntl, wait, rlimit, clocks
- **Stevens & Rago** — *Advanced Programming in the UNIX Environment* (APUE)
- Companions: `systems/sysprog` (process/IPC/reactor), `networks/socket-programming`, `languages/c`
