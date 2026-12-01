# 00 — JVM Basics

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
source → javac → .class → JVM verify/link/init → interpret/JIT
primitive vs reference · equals/hashCode contract · String interning traps
```

## Do This

1. Open each `src/lab_00_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 00-01
./scripts/run-lab.sh 00-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

The JVM loads bytecode, verifies it, links (resolve symbols), then initializes classes. Experts reason about **identity vs equality**, the `equals`/`hashCode` contract (equal objects → equal hash), and when value types (records later) beat hand-rolled DTOs. Autoboxing creates objects; comparing boxed ints with `==` is a landmine outside the cached range. `String` is immutable; `==` on strings is identity, not content — always prefer `.equals` unless you have a proven interned constant.

## Common Mistakes

- Using `==` for String / Integer content equality.
- Breaking hashCode when equals is overridden (HashMap silent bugs).
- Assuming Integer cache covers all ints.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why can two equal Integers fail `==`?
2. What must hold between equals and hashCode?
3. What does class initialization guarantee about static finals?


## Diagram

```text
.java ──▶ javac ──▶ .class ──▶ JVM (JIT/GC)
  heap objects · stack frames · classloader
```

## Labs

- `00-01` — Equals & hashCode contract
- `00-02` — Boxing & identity traps

```bash
./scripts/run-lab.sh 00-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
