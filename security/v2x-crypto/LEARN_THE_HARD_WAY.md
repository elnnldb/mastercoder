# Learn the hard way

1. Wipe AES-CCM seal; rebuild with unique nonces and AAD binding.
2. Rebuild ECIES: ephemeral ECDH → HKDF → AES-CCM; never reuse ephemeral.
3. Reconstruct an implicit pubkey from Qu + e + Pca without the private key.
4. Expand a butterfly batch via HKDF; prove indices are domain-separated.
5. SM2 requires DistId — signing without it is a lab failure mode.
