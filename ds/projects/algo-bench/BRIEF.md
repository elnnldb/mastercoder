# algo-bench

```
projects/algo-bench/
  Cargo.toml          # criterion optional
  benches/sort.rs
  benches/dijkstra.rs
  BEFORE_AFTER.md
```

Compare your mergesort/heap/Dijkstra against `slice::sort_unstable` / `BinaryHeap` patterns.
Report input sizes and ns/iter or ms totals.
