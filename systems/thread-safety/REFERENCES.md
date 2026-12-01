# Standards & references — thread-safety

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-thread-safety-mindset` | Rust Fearlessly Concurrent; data race definitions | labs |
| `01-mutex-lock-order` | Lock ordering deadlock prevention | labs |
| `02-deadlock-detect-sketch` | Wait-for graph cycle detection | labs |
| `03-rwlock-readers-writers` | Reader-writer lock semantics | labs |
| `04-atomics-happens-before` | C11/Rust memory order labels | labs |
| `05-thread-safe-counter` | Atomic fetch_add patterns | labs |
| `06-mpmc-queue-sketch` | Bounded MPMC queue sketch | labs |
| `07-happens-before-edge` | Sync event vector clock lite | labs |
| `08-false-sharing-pad` | Cache line padding | labs |
| `09-thread-park-timeout` | Park timeout join semantics | labs |
| `10-interruptible-cancel` | Cooperative cancellation | labs |
| `11-barrier-sync` | Cyclic barrier semantics | labs |
| `12-treiber-stack-aba` | Treiber stack + tagged pointers | labs |
| `13-delivery-thread-safety-gate` | Concurrency ship checklist | labs |

Companions: `languages/rust/08-concurrency, languages/c/08-pthreads, sysprog/07-threads-sync`
