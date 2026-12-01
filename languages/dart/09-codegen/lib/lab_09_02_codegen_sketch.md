# Lab 09-02 — build_runner / codegen sketch

Write answers in this file (no Dart required).

1. Sketch a `build.yaml` that runs a builder on `lib/**.dart` producing `.g.dart`.
2. List three package ecosystems that use codegen (e.g. json_serializable) and what they generate.
3. Explain why committed generated files vs CI-generated — pick a policy and defend it.
4. What breaks if two builders fight over the same output extension?

Checkpoint: explain to a peer why mirrors were rejected for your use case in favor of codegen.

## Answers

1. **Minimal `build.yaml` sketch**

```yaml
targets:
  $default:
    builders:
      my_pkg|my_builder:
        enabled: true
        generate_for:
          - lib/**.dart
        options:
          # builder-specific knobs
```

A typical builder declares `buildExtensions: {'.dart': ['.g.dart']}` so each
`lib/foo.dart` can emit `lib/foo.g.dart`. Run with `dart run build_runner build`
(or `watch`). Prefer `generate_for` so tests/tooling sources do not explode the
graph. Part files (`part 'foo.g.dart';`) keep generated members in the same
library as hand-written code.

2. **Three codegen ecosystems**

| Package | Generates |
|---------|-----------|
| `json_serializable` | `fromJson` / `toJson`, nested converters, field rename via `@JsonKey` |
| `freezed` / `built_value` | Immutable unions, `copyWith`, equality, pattern-friendly types |
| `riverpod_generator` / `mockito` / `go_router_builder` | Provider wiring, mocks, typed route parsers |

Others worth knowing: `source_gen` (base), `drift` (SQL ↔ Dart), `retrofit` (HTTP clients).

3. **Commit vs CI-only — pick a policy**

**Prefer committing `*.g.dart` for libraries and apps that consumers/CI must
resolve without a generator pass**, especially pub packages: dependents do not
run your builders. Commit + `build_runner` in CI as a *drift check*
(`build --delete-conflicting-outputs` then `git diff --exit-code`) so PRs fail
when sources and outputs diverge.

CI-only generation fits monorepo apps where every pipeline already runs
`build_runner` and artifacts never ship as source packages. Cost: slower clones
for contributors who forget to generate; harder code review of “what actually
compiles” unless CI gates are strict.

4. **Two builders, same extension**

`build_runner` requires unique output paths. Two builders claiming `.g.dart` for
the same input fight: conflicting outputs, non-deterministic overwrites, or a
hard build failure (`unexpected output` / colliding assets). Fix by distinct
extensions (`.freezed.dart`, `.g.dart`, `.config.dart`), `applies_builders` /
`required_inputs` ordering, or combining into one builder. Silent last-writer-wins
is how production ships half-updated serializers.
