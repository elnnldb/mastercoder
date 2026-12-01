# 16 — Crash symbolicate façade

> **FIDELITY:** Teaching sketch / host façade — ProGuard/R8 mapping line parse sketch; **not** full `retrace` / R8 tooling.

Obfuscated Play crashes without a mapping index leave only short class names and guesswork.

## Mental model

- Parse class mapping lines (`Original -> obfuscated:`).
- Retrace stack frames by replacing the obfuscated class prefix.
- Unmapped frames stay as-is.

## Diagram

```text
  mapping.txt
    com.example.Foo -> a.b.c:
         │
         ▼
   index[obfuscated] = original
         │
  crash: a.b.c.doWork
         │
         ▼
  retrace → com.example.Foo.doWork
```

## Labs

- `16-01` — ProGuard/R8 class mapping line parse
- `16-02` — Retrace frame / stack via index

```bash
./scripts/run-lab.sh 16-01
./scripts/run-lab.sh 16-02
```

## Checkpoint

1. How do you distinguish a class line from a method line?
2. What happens when the obfuscated class is missing from the index?
3. Why is this marked FIDELITY / façade?

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + R8/ProGuard mapping docs (industry) + [Play policies](https://play.google.com/about/developer-content-policy/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
