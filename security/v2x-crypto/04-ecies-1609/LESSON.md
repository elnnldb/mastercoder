# 04 — ECIES (1609.2-style teaching profile)

```
  ephemeral sk  --ECDH-->  shared  --HKDF-->  AES-128 key+nonce material
       |                                         |
   send eph pk                            AES-CCM(seal)
```

**NOT wire-identical** to every OEM ECIES parameter set — teaches the shape.
