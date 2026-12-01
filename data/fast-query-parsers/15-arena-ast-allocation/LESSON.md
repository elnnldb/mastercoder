# 15 — Arena AST allocation

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Focus: bump arena for AST nodes.

Companion: [`../../sql-rdbms/`](../../sql-rdbms/), [`../../data-formats/`](../../data-formats/),
[`../../../networks/messaging-ext/`](../../../networks/messaging-ext/).

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
**FIDELITY:** sketches claim exact round-trip / zero-copy / reject only when the lab proves it.

## Standards

- **PRIMARY:** Industry practice (bump / arena AST allocation)
- See also track [REFERENCES.md](../REFERENCES.md)

## Diagram

```text
  BumpArena --alloc--> NodeId
       |
       v
  Ast stored in arena slices (no per-node Box)
```

## Labs

- `lab_15_01_bump_arena_alloc` — Bump arena alloc
- `lab_15_02_ast_nodes_in_arena` — AST nodes in arena

```bash
make lab 15-01
# or: cargo test -p m15_arena_ast_allocation --lib
```

## Do This

1. Read this lesson.
2. Run green: `cargo test -p m15_arena_ast_allocation` or `make lab 15`
3. Study implementations + comments line by line.
4. Wipe function bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Silent truncate instead of reject / NeedMore.
- Copying bytes when a Span would suffice.
- Changing string escape bytes during “normalize.”
- Accepting unknown SQL/JQL constructs instead of fail-closed.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep lossless claims honest (reject > truncate)?
