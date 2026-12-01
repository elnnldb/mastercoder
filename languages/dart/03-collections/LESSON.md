# 03 — Collections & Iterables (expert floor)

If you reach for `for` before `map`/`where`/`fold`, slow down — but also know when imperative wins.

## Mental model

```
Iterable = lazy pipeline    List/Set/Map = eager materialization
Iterator = pull protocol    collection-if/for/spread = declarative literals
```

## Do This

1. Implement frequency maps, pipelines, custom iterators, and collection literals.
2. Trace one `where`/`map`/`fold` chain on paper before running.
3. Run:

```bash
./scripts/run-lab.sh 03-01
./scripts/run-lab.sh 03-02
./scripts/run-lab.sh 03-03
./scripts/run-lab.sh 03-04
```

4. Break `moveNext` so it returns true once past `end` — watch for-in hang or miscount.

## What You Should See

- Word counts, sorted intersections, and stable unique match the test maps/lists.
- `sumEvenSquares([1,2,3,4])` is `20`; groupBy preserves insertion of keys as first seen.
- `IntRange(1,3)` → `[1,2,3]`; inverted range is empty.
- Collection-if/for/spread builds `[0, 9, 1, 4]` without manual `add` soup.

## Explanation (hardcore depth)

**List / Map / Set** are eager materializations with different contracts: ordered random access, key→value, uniqueness. LinkedHashMap/Set preserve insertion order — do not assume that for every Map implementation you might swap in.

**Iterable pipelines** are lazy until you collect (`toList`) or iterate. Chaining `where`/`map`/`expand`/`fold` avoids intermediate lists when you consume once. Imperative loops win for early exits, index math, and hot paths — experts choose deliberately.

**Custom Iterable** means implementing the pull protocol correctly: `moveNext` advances and returns whether a current element exists; `current` is only valid after a successful `moveNext`. Empty ranges must return `false` on the first `moveNext`. for-in is just sugar over this protocol.

**Collection-if / for / spread** are declarative list/map literals. They compile to efficient builders — use them for conditional payloads and child lists instead of temporary buffers.

## Common Mistakes

- Assuming `xs.map(...)` runs immediately (it does not until listened/collected).
- Returning `true` from `moveNext` when past the end — infinite for-in or stale `current`.
- Deduplicating with `toSet().toList()` and losing first-seen order expectations.
- Mutating a map while iterating its keys.
- Building maps with repeated keys via spread and being surprised by last-write-wins.

## Extra Credit / Hard Mode

1. Wipe lab bodies; re-implement blind in 48h.
2. Implement `IntRange` with a custom `step` without breaking empty/inverted cases.
3. Rewrite `groupBy` using only `fold` — no explicit `for`.

## Checkpoint (answer aloud)

Answer aloud:

1. Is `xs.map(...)` executed immediately?
2. What breaks if `moveNext` returns true but `current` is stale?
3. Why does `toSet().toList()` differ from `uniquePreserveOrder`?


## Diagram

```text
Collection
  ├─ sequence: index / iterate
  ├─ map:      key → value
  └─ set:      unique membership
  grow · shrink · iterate · transform
```

## Labs

- `03-01` — List/Map/Set mastery
- `03-02` — Iterable pipelines
- `03-03` — Custom Iterable
- `03-04` — collection-if/for/spread

```bash
./scripts/run-lab.sh 03-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
