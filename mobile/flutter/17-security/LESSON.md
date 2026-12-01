# 17 — Security

Tokens in prefs, open redirects, JS WebViews — classic mobile/web holes.

## Mental model

```
Secure vs prefs vs memory
Host+path allowlists
Strip script / block hosts
```

## Diagram

```text
  state change
       │
       ▼
  rebuild / diff widget|view tree
       │
       ▼
  render / commit
```

## Do This

Study 17-01…17-03. Storage policy; deep link prefixes; xssHygiene.

```bash
./scripts/run-lab.sh 17-01
```

## What You Should See

secure for secrets; /redirect denied; script removed.

## Explanation

mayLog redacts tokens. Path prefix required. allowWebViewNavigation host-gates.

## Common Mistakes

Logging refresh_token; host-only allow; jsEnabled true on untrusted hosts.

## Extra Credit / Hard Mode

Add token key table; HARD MODE 17-02.

After green: delete function/widget bodies (keep signatures + tests), wait 48h, re-implement **blind** until green again. That is the hard way.

## Checkpoint

1. When StorageKind.memory?
2. Why pathPrefixes?
3. What does xssHygiene remove?

## Standards

**PRIMARY:** Flutter framework docs + [Flutter style guide](https://github.com/flutter/flutter/wiki/Style-Guide-for-Flutter-Repo); language floor = Dart spec.
Track catalog: [REFERENCES.md](../REFERENCES.md).
