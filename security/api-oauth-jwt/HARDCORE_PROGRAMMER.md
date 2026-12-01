# Hardcore bar

- Median lab ≥40 LOC; JWT sign/verify and PKCE S256 assertable.
- Named failure modes: pkce-plain-rejected, alg-none, alg-confusion, dpop-htu-mismatch, bola-object-mismatch, mtls-san-mismatch, unconstrained-high-risk.
- Capstone harness rejects alg=none, PKCE mismatch, DPoP htu mismatch, BOLA, mTLS SAN mismatch.
- Ethics: DEFENSIVE / validate / fail-closed only.
