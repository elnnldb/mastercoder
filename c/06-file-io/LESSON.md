# 06 — File I/O

Check every `fopen` / `fread` / `fwrite` / `fclose`. Distinguish text and binary.
Never ignore `ferror` after a short read.

## Labs

- `06-01` — Text stdio R/W
- `06-02` — Binary I/O

## Checkpoint

1. Why open binary files with `"rb"` / `"wb"` even on Unix?
2. What does a short `fread` mean?
3. How do you report both errno and a domain message?
