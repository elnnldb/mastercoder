# 00 — V2X crypto mindset

```
  [BSM/CAM] --sign/encrypt--> [1609.2 / ETSI SPDU] --verify--> [app]
        |                         |
   ECDSA/SM2                 AES-CCM / ECIES
```

**WHY:** PKI alone does not secure the air interface; message crypto does.
**ETHICS:** verify/seal only — never forge or deanonymize.
