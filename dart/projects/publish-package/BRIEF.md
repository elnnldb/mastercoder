# publish-package

**Proves:** API-locked library ready for `dart pub publish --dry-run`

Scaffold when you reach this capstone:

```
projects/publish-package/
  pubspec.yaml
  lib/
  test/
  CHANGELOG.md
  LICENSE
  README.md
```

Checklist:

1. Minimal export barrel (18-02)
2. Semver story documented (18-01)
3. pubspec hygiene: description, repository/homepage, topics (18-03)
4. `dart pub publish --dry-run` clean (when SDK available)

Prefer tests that fail first. Start from module 18.
