# Start here

Goal: **hardcore mastery** of **defensive API OAuth / JWT / DPoP / mTLS gates** — PKCE S256, PAR/RAR parsers, DPoP field checks, HS256/RS256 verify with alg allowlists, client-cert binding, OWASP API Top 10 style deny gates, sender-constrained tokens. **No** token theft, credential stuffing, MFA bypass, or IdP exploit kits.

Companions: `security/otp-captcha`, `security/crypto`, `networks/api-gateway`.

```bash
cd mastercoder/security/api-oauth-jwt
make lab 00-01
make test
```

**Fidelity:** teaching façades / not a full IdP. Labs assert fail-closed validators — they do not implement authorization servers, consent UX, or token minting pipelines end-to-end.
