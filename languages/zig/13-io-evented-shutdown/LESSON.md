# 13 — IO / Evented Shutdown

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

A threaded accept/work loop is an evented server sketch: producers enqueue
connections (or jobs), workers block until work or **shutdown**. Teardown must
wake waiters, refuse new work, drain or drop in-flight jobs, then join.


## Diagram

```text
event loop / IO
  shutdown signal ──▶ stop poll ──▶ cancel ops
  flush · close fds · exit
```

## Labs

- `lab_13_01_threaded_server` — Threaded accept/work loop with stop flag
- `lab_13_02_clean_teardown` — Drain then join (no stuck workers)

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 13` or per-file `zig test`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Setting `stop` without broadcasting waiters.
- Joining before the queue is empty (or deciding to drop — be explicit).
- Accepting new work after stop.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

**PRIMARY:** [Zig Language Reference](https://ziglang.org/documentation/master/) (pin to your toolchain version).
Track catalog: [REFERENCES.md](../REFERENCES.md).
