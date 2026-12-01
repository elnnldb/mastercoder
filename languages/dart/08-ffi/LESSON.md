# 08 — FFI & Native (expert floor)

FFI is where Dart meets native UB. Treat every pointer like a loaded gun.

## Mental model

```
Pointer / Struct → layout + lifetime
Arena → bulk free
Safe wrapper → invariants + single free
```

## Do This

1. Read `lab_08_01` … `lab_08_03` headers (WHY / WORKED EXAMPLE).
2. Run `./scripts/run-lab.sh 08-01` then `08-02`, `08-03` — expect green.
3. Trace: who owns free — caller, arena, or wrapper?
4. HARD MODE: wipe bodies; rebuild blind until green.

## What You Should See

```
Running 08-ffi :: lab_08_01_pointer_struct_test.dart
All tests passed!
```

`08-01`: point round-trip + offset 100→116. `08-02`: sequential alloc + overflow/reset. `08-03`: free-once contract.

## Explanation (hardcore depth)

**Layout (08-01):** Native structs are bytes with endianness and alignment.
`ByteData` float64 LE pairs mirror what `Struct` subclasses declare. Pointer
`offset` is byte arithmetic — confusing it with element counts is a classic
off-by-N bug when stride ≠ 1.

**Arena (08-02):** Bump allocate within a capacity; `freeAll` resets the cursor.
Request-scoped arenas beat pairwise malloc/free for temporary native buffers.
Overflow must fail loudly (`StateError`), not wrap.

**Safe wrapper (08-03):** Hide the address behind an opaque handle. `create`
rejects null (0). `free` nulls the slot and refuses a second free. `address`
throws after free — use-after-free becomes a Dart exception instead of native UB.
Never return raw `Pointer` from public package APIs.

## Common Mistakes

- Exposing `Pointer<T>` on public methods.
- Freeing arena blocks individually then calling `freeAll` (double-free).
- Assuming host endianness without documenting it.
- Skipping the null-handle check (`addr == 0`).
- Trusting the caller to free exactly once without enforcement.

## Extra Credit / Hard Mode

- Add alignment rounding to `Arena.alloc`.
- Wrap `NativeHandle` in a `Finalizer` as a safety net (still prefer explicit free).
- 48h wipe: rebuild all three labs from signatures + tests only.

## Checkpoint (answer aloud)

1. What happens on double-free in your wrapper?
2. Why is returning Pointer from a public method a smell?
3. When do you prefer an arena over per-call malloc/free?


## Diagram

```text
Dart ──▶ ffi.DynamicLibrary ──▶ native C/Rust
  Pointer<T> · Arena · NativeCallable
  own native lifetimes explicitly
```

## Labs

- `08-01` — Pointer / Struct sketch
- `08-02` — Arena / allocator
- `08-03` — Safe wrapper contract

```bash
./scripts/run-lab.sh 08-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
