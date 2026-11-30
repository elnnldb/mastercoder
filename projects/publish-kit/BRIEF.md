# publish-kit

Ship a tiny real library locally (npm pack — no need to publish public):

```
projects/publish-kit/
  package.json          # from lab 18-02 patterns
  src/index.ts          # Result helpers or safeHref
  src/*.test.ts
  tsconfig.json
  README.md
  CHANGELOG.md
```

Prove:

```bash
npm test
npm pack --dry-run     # only dist + README + LICENSE + package.json
```

Use `exports`, `sideEffects: false`, peerDeps if React touched. Document semver policy in README.
