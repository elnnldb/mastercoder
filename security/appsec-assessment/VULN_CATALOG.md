# Vulnerability / mechanism catalog (defenders)

**AUTHORIZED ASSESSMENT ONLY.** Rows describe how a weakness arises, what to look for in *your* app/fixtures, and how to remediate. **No exploit code, payloads, or bypass cookbooks.**

Ethics: You only assess systems you own or have written authorization for.

Human index of mechanisms taught in modules 16–18. Labs own the structured `VulnMechanism` records and tests.

| ID | Name | CWE | OWASP / API | Detect (one-liner) | Remediate (one-liner) | Lab |
|----|------|-----|-------------|--------------------|-----------------------|-----|
| inj-sql | SQL Injection (class) | CWE-89 | A03 | Query concat / missing bind params in fixtures | Parameterized queries + allowlist identifiers | [16-02](./16-vuln-catalog-core/) |
| inj-command | OS Command Injection (class) | CWE-78 | A03 | Shell spawn with user strings | Avoid shell; argv + allowlist | [16-02](./16-vuln-catalog-core/) |
| inj-ldap | LDAP Injection (class) | CWE-90 | A03 | Raw filter concatenation | Escape / bind filter components | [16-02](./16-vuln-catalog-core/) |
| inj-template | Template Injection (class) | CWE-1336 | A03 | User content evaluated as template | Never eval user templates; sandbox | [16-02](./16-vuln-catalog-core/) |
| xss-reflected | Reflected XSS (type) | CWE-79 | A03 | Request echoed into HTML without encoder | Contextual encoding + CSP | [16-02](./16-vuln-catalog-core/) |
| xss-stored | Stored XSS (type) | CWE-79 | A03 | Persisted fields render as raw HTML | Encode on output | [16-02](./16-vuln-catalog-core/) |
| xss-dom | DOM XSS (type) | CWE-79 | A03 | Unsafe client sinks with URL/hash data | Safe DOM APIs / Trusted Types | [16-02](./16-vuln-catalog-core/) |
| csrf | CSRF | CWE-352 | A01 | State-changing POSTs without CSRF/SameSite | Tokens / Fetch metadata / SameSite | [16-03](./16-vuln-catalog-core/) |
| xxe | XXE | CWE-611 | A05 | XML parser allows external entities | Disable DTD/XXE; harden parser | [16-03](./16-vuln-catalog-core/) |
| path-traversal | Path Traversal | CWE-22 | A01 | User path joined without base-dir check | Canonicalize + stay under base | [16-03](./16-vuln-catalog-core/) |
| open-redirect | Open Redirect | CWE-601 | A01 | Raw `next`/`returnUrl` redirects | Allowlist destinations | [16-03](./16-vuln-catalog-core/) |
| idor-bola | IDOR / BOLA | CWE-639 | A01 | Object IDs without ownership check | Server-side object authz | [16-03](./16-vuln-catalog-core/) |
| mass-assignment | Mass Assignment | CWE-915 | A01 | Privileged fields bind from client body | Explicit DTO allowlists | [16-03](./16-vuln-catalog-core/) |
| insecure-deser | Insecure Deserialization (class) | CWE-502 | A08 | Native deserialize of untrusted blobs | JSON+schema; MAC; no native deser | [16-03](./16-vuln-catalog-core/) |
| ssrf | SSRF | CWE-918 | A10 | Outbound fetch of user URLs | Egress allowlist; block metadata | [16-03](./16-vuln-catalog-core/) |
| sec-headers-misconfig | Security headers misconfig | CWE-693 | A05 | Missing CSP/HSTS/XCTO on fixtures | Baseline security headers | [16-03](./16-vuln-catalog-core/) |
| authn-weak-credentials | Weak / default credentials | CWE-521 | A07 | Weak policy or default admin in fixtures | Strong policy + MFA + rotate defaults | [17-01](./17-vuln-catalog-auth-session/) |
| authn-user-enum | User enumeration | CWE-203 | A07 | Distinct login/reset messages by user | Uniform errors + rate limits | [17-01](./17-vuln-catalog-auth-session/) |
| authn-no-lockout | Missing lockout / throttle | CWE-307 | A07 | Unlimited failed-login attempts | Rate-limit + lockout + alert | [17-01](./17-vuln-catalog-auth-session/) |
| password-storage-failure | Password storage failure | CWE-916 | A02 | Plaintext / fast hash in fixtures | Argon2id/bcrypt/scrypt KDF | [17-01](./17-vuln-catalog-auth-session/) |
| cred-stuffing-awareness | Credential stuffing (defense awareness) | CWE-307 | A07 | Missing rate-limit / breach-check presence | Rate-limit + MFA + breach checks | [17-02](./17-vuln-catalog-auth-session/) |
| api-bola | API BOLA | CWE-639 | API1 | IDs without object authz in policy | Object-level authz deny-by-default | [18-01](./18-vuln-catalog-api-cloud/) |
| api-bfla | API BFLA | CWE-285 | API5 | Admin functions missing role gate | Function-level authz | [18-01](./18-vuln-catalog-api-cloud/) |
| api-excessive-exposure | Excessive data exposure | CWE-213 | API3 | Full objects / secrets in responses | DTO projection; never return secrets | [18-01](./18-vuln-catalog-api-cloud/) |
| api-no-rate-limit | Lack of rate limiting | CWE-770 | API4 | No quotas on auth/search/export | Rate limits + quotas | [18-01](./18-vuln-catalog-api-cloud/) |
| ssrf-cloud-metadata | SSRF → cloud metadata | CWE-918 | A10 | User URLs can reach link-local/metadata | Block metadata ranges; IMDSv2 | [18-02](./18-vuln-catalog-api-cloud/) |

## Checklists (not full mechanism rows)

| Area | What | Lab |
|------|------|-----|
| MFA bypass *classes* | remember-device, backup codes, disable-without-MFA, admin without MFA | [17-01](./17-vuln-catalog-auth-session/) |
| Session fixation / hijack *checks* | rotate on login, Secure/HttpOnly, timeout, logout invalidate, binding | [17-02](./17-vuln-catalog-auth-session/) |
| JWT misconfig | `alg:none` reject (detect-item awareness), alg allowlist, exp, secret, aud/iss | [18-02](./18-vuln-catalog-api-cloud/) |
| CORS misconfig | no `*`+credentials, no origin reflect, tight methods, documented allowlist | [18-02](./18-vuln-catalog-api-cloud/) |

## WSTG coverage

See module [19-wstg-coverage-map](./19-wstg-coverage-map/) for category → catalog mapping, coverage %, and intentional gaps (e.g. dedicated error-handling catalog).

## Intentionally excluded

- Exploit / PoC code, SQLi/XSS payloads, bypass cookbooks
- Credential stuffing *how-to*, password cracking, JWT forgery tutorials
- Live unauthorized scanning or attack procedures against third-party systems
