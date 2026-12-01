# Learn the hard way

1. Wipe PKCE/JWT helpers; rebuild against named failure modes (plain-when-S256, alg=none, SAN mismatch).
2. Never log raw access tokens, refresh tokens, or client secrets in plaintext telemetry.
3. Alg allowlists and sender constraints are mandatory — signature match alone is not enough.
4. These labs are **validate / fail-closed** — not token theft, credential stuffing, or MFA bypass PoCs.
5. PAR/RAR and DPoP modules are field-catalog façades — not a full AS or resource-server stack.
