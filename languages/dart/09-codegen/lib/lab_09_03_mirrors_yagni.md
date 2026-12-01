# Lab 09-03 — mirrors YAGNI kata

Dart mirrors (`dart:mirrors`) are unavailable on many AOT targets and hurt tree-shaking.

1. Name two features people reach for mirrors to implement.
2. For each, give a YAGNI or codegen alternative.
3. When — if ever — would you accept mirrors in a Dart CLI tool?

Write ≤1 page. Check the box in TRACK when you can teach this without notes.

## Answers

1. **Two features people grab mirrors for**

- **Runtime DI / service location:** scan libraries for `@Injectable` types and
  construct graphs reflectively.
- **Serialization / ORM mapping:** read fields and annotations at runtime to
  build JSON or SQL without handwritten `fromJson`.

(Honorable mention: test spies that invoke private members — also a smell.)

2. **YAGNI / codegen alternatives**

- **DI:** Explicit constructors + interfaces (module 11 ports), or
  `riverpod_generator` / `injectable` *codegen* that emits the graph at build
  time. No runtime scan; tree-shaking keeps unused providers out of AOT.
- **Serialization:** `json_serializable` / `freezed` emit typed codecs. Schema
  changes fail the build, not production. For one-off maps, a function beats a
  mirror framework (YAGNI).

3. **When mirrors are acceptable**

Rarely. Accept `dart:mirrors` only in **JIT-only developer tooling** that never
ships to Flutter mobile/web AOT or `dart compile exe` — e.g. an internal REPL,
a Dart VM exploratory script, or a codemod prototype where reflection speed of
iteration outweighs deployability. The moment the tool must run AOT, on Flutter,
or as a published CLI binary, replace mirrors with codegen or explicit registries.

**Teach without notes:** mirrors fight tree-shaking and AOT; annotations +
`build_runner` move reflection to compile time; prefer boring explicit code until
a generator earns its keep.
