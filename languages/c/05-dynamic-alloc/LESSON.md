# 05 — Dynamic Allocation

Heap ownership is a convention: every `malloc` needs a matching `free` on every
path (including errors). Prefer clear transfer of ownership in API docs.

## Mental model

```
malloc(n) → pointer | NULL
realloc(p, n) → may move; old pointer invalid on success
free(p) → p becomes dangling — do not use
```


## Diagram

```text
malloc(n) ──▶ heap block ──▶ use ──▶ free(p)
                 │
              realloc / calloc
  own every block · one free · no use-after-free
```

## Labs

- `05-01` — malloc / free ownership
- `05-02` — realloc grow

## Checkpoint

1. What must you do with the old pointer after successful `realloc` that moved?
2. Why check `malloc` for NULL even on desktops?
3. How do you free a nested structure (array of pointers)?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
