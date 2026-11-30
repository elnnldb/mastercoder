# 05 — Dynamic Allocation

Heap ownership is a convention: every `malloc` needs a matching `free` on every
path (including errors). Prefer clear transfer of ownership in API docs.

## Mental model

```
malloc(n) → pointer | NULL
realloc(p, n) → may move; old pointer invalid on success
free(p) → p becomes dangling — do not use
```

## Labs

- `05-01` — malloc / free ownership
- `05-02` — realloc grow

## Checkpoint

1. What must you do with the old pointer after successful `realloc` that moved?
2. Why check `malloc` for NULL even on desktops?
3. How do you free a nested structure (array of pointers)?
