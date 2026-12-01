# 18 — Package Delivery (expert floor)

Shipping a package means semver, minimal pub surface, and pub.dev hygiene.

## Mental model

```
semver → trust contract with dependents
public API → what you can never casually rename
pub.dev → metadata, topics, repo links
```

## Do This

1. Read this lesson; explain why export surface is part of the product.
2. Study `18-01` … `18-03` — predict bump / minimize / `isReady` before running.
3. `./scripts/run-lab.sh 18-01` → `18-02` → `18-03` — expect green.
4. List every name you would export from a tiny util package; mark accidental internals.
5. **HARD MODE:** wipe bodies; rebuild blind; 48h redo of semver + hygiene together.

## What You Should See

- Breaking+feature → major; `1.2.3` + minor → `1.3.0`.
- Minimized surface drops `_` and `.impl.` names.
- Ready package: description + repo, not `publish_to: none`; problems non-empty otherwise.

## Explanation (hardcore depth)

Semver priority: **breaking > feature > fix**. Major resets lower digits because dependents must re-evaluate. Public API is a forever rename tax — hide `_` and implementation barrels before first publish. pub.dev hygiene (description, homepage/repository, not accidentally `publish_to: none`) is delivery readiness, scored by both humans and the site.

## Common Mistakes

- Patch bump for a renamed public type.
- Exporting `src/` implementation libraries “just for tests.”
- Empty description or private `publish_to` on a package you meant to share.
- Treating optional named params as always non-breaking without thinking about required positional shifts elsewhere.

## Extra Credit / Hard Mode

- Write a one-page API review checklist before first `dart pub publish --dry-run`.
- Diff two package versions and classify each change as major/minor/patch.
- Add topics + CHANGELOG entries that tell upgrade truth for a breaking rename.

## Checkpoint (answer aloud)

1. Adding an optional named param — major or minor?
2. Why minimize `export`?
3. What three signals make `PubHygiene.isReady` true?


## Diagram

```text
src ──▶ build ──▶ package ──▶ registry
                 │         │
              version    API surface
              semver     (public vs internal)
```

## Labs

- `18-01` — Semver Dart APIs
- `18-02` — Public API surface
- `18-03` — pub.dev hygiene

```bash
./scripts/run-lab.sh 18-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
