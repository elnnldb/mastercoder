# 08 — IO & NIO.2

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
Path/Files · streams vs channels · charset discipline
buffer flips · never assume default charset for protocols
```

## Do This

1. Open each `src/lab_08_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 08-01
./scripts/run-lab.sh 08-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Prefer `java.nio.file.Path`/`Files` over legacy `File` for modern code. Always specify charset for text (UTF-8). Use buffered streams for throughput. Channels and ByteBuffers matter for high-performance IO — remember flip/clear. Temp files need try-with-resources and delete-on-exit discipline in tests. Never concatenate paths with string `+` across OSes — use `Path.resolve`.

## Common Mistakes

- new String(bytes) without charset.
- Forgetting to flip a ByteBuffer before read.
- Leaving temp files behind.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why specify StandardCharsets.UTF_8?
2. Path.resolve vs string concat?
3. When Files.readAllBytes is wrong?


## Diagram

```text
InputStream/Reader  vs  Path/Files (NIO.2)
  Channel · Buffer · Selector (async I/O)
  try-with-resources closes Autocloseable
```

## Labs

- `08-01` — Path round-trip UTF-8
- `08-02` — Streaming line filter

```bash
./scripts/run-lab.sh 08-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
