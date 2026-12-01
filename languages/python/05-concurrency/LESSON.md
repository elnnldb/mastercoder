# 05 — Concurrency (Threads/Process)

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
threads (shared mem, GIL) │ processes (IPC)
  concurrent.futures · multiprocessing
  asyncio for I/O-bound concurrency
```

## Labs

- `lab_05_01_thread_safe_counter` — Locks, atomics discipline
- `lab_05_02_process_pool_map` — ProcessPoolExecutor patterns

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 05` or `pytest 05-concurrency/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Skimming green tests without reconstructing the design.
- Weakening tests to match a broken mental model.
- Copy-pasting without predicting the next line.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

**PRIMARY:** [Python Language Reference](https://docs.python.org/3/reference/) + key PEPs (8, 484, 492, 572, packaging).
Track catalog: [REFERENCES.md](../REFERENCES.md).
