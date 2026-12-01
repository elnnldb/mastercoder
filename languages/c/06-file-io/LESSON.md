# 06 — File I/O

Check every `fopen` / `fread` / `fwrite` / `fclose`. Distinguish text and binary.
Never ignore `ferror` after a short read.


## Diagram

```text
fopen ──▶ FILE* stream ──▶ fread/fwrite/fgets
   │                         │
 mode r/w/a               fflush / fclose
  fd under the hood · check errors every call
```

## Labs

- `06-01` — Text stdio R/W
- `06-02` — Binary I/O

## Checkpoint

1. Why open binary files with `"rb"` / `"wb"` even on Unix?
2. What does a short `fread` mean?
3. How do you report both errno and a domain message?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
