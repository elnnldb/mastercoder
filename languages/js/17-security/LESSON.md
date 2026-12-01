# 17 — Security for JS / TS / React

Hardcore programmers ship **safe defaults**. Security is not a separate optional module in prod.

## Browser / React

| Risk | Defense |
|------|---------|
| XSS | Never `dangerouslySetInnerHTML` with untrusted HTML; sanitize; prefer text nodes |
| href/js URLs | Validate `https:` only for user-provided links |
| Open redirect | Allowlist redirect targets |
| CSRF | SameSite cookies; tokens for cookie-auth APIs |
| Clickjacking | CSP `frame-ancestors`, X-Frame-Options |

## JavaScript language traps

- **Prototype pollution** — merging untrusted JSON into objects with `__proto__` / `constructor`
- **ReDoS** — evil regex on user input
- **Dynamic code** — `eval`, `new Function`, `setTimeout(string)` — ban in app code
- **Object injection** — `obj[userKey] =` without key allowlist

## Supply chain (npm)

- Lockfiles committed (`package-lock.json` / `pnpm-lock.yaml`)
- `npm audit` + triage (not blind ignore)
- Pin actions/digests in CI; least privilege tokens
- Review `postinstall` scripts on unfamiliar packages
- Prefer maintained libs; check install base vs abandonware

## Secrets

- Never ship secrets in renderer bundles or public repos
- Electron: secrets in main/OS keychain; not in `localStorage`
- Redact in logs (module 13)

## CSP mindset

Content-Security-Policy reduces XSS blast radius. `'unsafe-inline'` for scripts undoes much of it.


## Diagram

```text
Trust boundary
  untrusted input ──▶ validate/sanitize ──▶ core logic
                         │
                    deny by default
  secrets → vault/env (never repo) · least privilege
```

## Labs

Sanitize URL/href, safe deep merge (anti-pollution), dependency allowlist, **CSP** (17-04), and **ReDoS bounds** (17-05: size caps, no nested-quantifier user regex) — **defensive** only.

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
