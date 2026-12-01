# Standards & references — async-parallel

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-async-parallel-mindset` | Tokio guide; concurrency vs parallelism | labs |
| `01-future-state-machine` | Future trait poll state machine | labs |
| `02-async-task-queue` | Executor run queues | labs |
| `03-cancellation-token` | Cancellation token propagation | labs |
| `04-timeout-select-race` | select! race safety | labs |
| `05-structured-concurrency` | Nursery scope patterns | labs |
| `06-backpressure-channel` | Bounded async channels | labs |
| `07-work-stealing-deque` | Chase-Lev deque sketch | labs |
| `08-data-parallel-chunk` | Chunk size tuning | labs |
| `09-pipeline-stages` | Stage graph fan-in/out | labs |
| `10-rayon-join-fork` | Fork-join divide conquer | labs |
| `11-cpu-io-classifier` | Scheduler pool routing | labs |
| `12-shutdown-drain` | Graceful drain semantics | labs |
| `13-delivery-async-parallel-gate` | Async service readiness | labs |

Companions: `languages/rust/09-async, python asyncio, compute concurrency`
