# 03 — Collections

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
List/Set/Map contracts · fail-fast iterators · ConcurrentHashMap
unmodifiable views ≠ immutable deep copies
```

## Do This

1. Open each `src/lab_03_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 03-01
./scripts/run-lab.sh 03-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Choose structures by access pattern: ArrayList for random access, LinkedHashMap for insertion order, TreeMap for sorted keys, ConcurrentHashMap for concurrent reads/writes without locking the whole map. Fail-fast iterators detect concurrent structural modification on non-concurrent collections — do not catch ConcurrentModificationException as control flow. `List.copyOf` / unmodifiable views prevent mutation of the view, not always of nested mutables.

## Common Mistakes

- Mutating a list while iterating with enhanced-for.
- Using HashMap as concurrent map.
- Assuming unmodifiable = deep immutable.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. When ConcurrentHashMap over Collections.synchronizedMap?
2. What does fail-fast actually guarantee?
3. Difference between List.of and new ArrayList<>(List.of)?


## Diagram

```text
Collection
  ├─ sequence: index / iterate
  ├─ map:      key → value
  └─ set:      unique membership
  grow · shrink · iterate · transform
```

## Labs

- `03-01` — Frequency map mastery
- `03-02` — Safe iteration & removal

```bash
./scripts/run-lab.sh 03-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
