# Learn the hard way

1. Wipe HOTP/TOTP; rebuild against RFC Appendix test vectors.
2. Never log raw OTP secrets or solved CAPTCHA answers in plaintext telemetry.
3. Replay stores and skew windows are mandatory — matching alone is not enough.
4. CAPTCHA labs are **issuance/verify/rate-limit** — not solver automation.
