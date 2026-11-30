# cache-engine

```
projects/cache-engine/
  Cargo.toml
  src/lib.rs
  src/lru.rs
  src/lfu.rs          # stretch
  NOTES.md            # complexity + eviction policy
```

Module 18. `get`/`put` must be amortized O(1) for LRU.
