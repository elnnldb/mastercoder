# api-oauth-harness

Adversarial gates (defensive / fail-closed):

1. `alg=none` JWT rejected by allowlist.
2. PKCE verifier/challenge mismatch denied.
3. DPoP `htu` mismatch denied.
4. BOLA object-id / owner mismatch denied.
5. mTLS SAN mismatch denied.

Fidelity: teaching façades — not a full IdP.
