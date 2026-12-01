# Start here

Goal: **hardcore mastery** of **HOTP (RFC 4226), TOTP (RFC 6238), and defensive CAPTCHA** — HMAC-SHA1 primitives, counter/time windows, replay stores, challenge bind/rate-lockout. **No** OTP brute-force kits, CAPTCHA-solving farms, or MFA bypass PoCs.

Companions: `security/iam-identity` (MFA step-up), `security/crypto`, `engineering/error-handling`.

```bash
cd mastercoder/security/otp-captcha
make lab 00-01
make test
```
