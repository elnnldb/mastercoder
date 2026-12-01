# 19 — Asyncio Graceful Shutdown

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.


## Diagram

```text
signal ──▶ loop.stop / cancel tasks
  TaskGroup shutdown ──▶ await cleanup
  close transports · flush · exit
```

## Labs

- `lab_19_01_cancelled_drain` — CancelledError-aware drain of pending work
- `lab_19_02_signal_graceful_stop` — Signal + asyncio graceful stop

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 19` or `pytest 19-asyncio-shutdown/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Swallowing CancelledError — tasks never stop.
- Cancelling without awaiting drain — resource leaks.
- Signal handlers that call blocking I/O.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

**PRIMARY:** [Python Language Reference](https://docs.python.org/3/reference/) + key PEPs (8, 484, 492, 572, packaging).
Track catalog: [REFERENCES.md](../REFERENCES.md).
