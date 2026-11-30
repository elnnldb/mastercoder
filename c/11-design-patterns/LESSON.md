# 11 — Design Patterns in C

Patterns that earn their keep: **opaque handles**, **vtable objects**, builders
as staged init. Skip pattern theater.

## Labs

- `11-01` — Opaque handle
- `11-02` — Vtable strategy object

## Checkpoint

1. Why allocate the real struct only in the `.c` file?
2. What belongs in the vtable vs in the instance struct?
3. When is a vtable YAGNI vs a single function pointer?
