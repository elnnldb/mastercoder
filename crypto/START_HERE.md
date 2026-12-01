# Start here

Goal: **hardcore mastery** of applied cryptography for engineers — defensive,
correct-use, production-minded.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## How this track teaches

Labs are **complete worked examples** with pytest contracts. No empty TODOs.

1. Read `LESSON.md`
2. Run tests green
3. Study WHY comments
4. Blank bodies; rebuild blind
5. Mark `progress/TRACK.md` only when you can teach

## Session 1

```bash
cd mastercoder/crypto
make venv          # creates .venv + pytest
make lab 00
```

## Path

```
00–04   threat model, hash, MAC, KDF, RNG
05–09   AEAD, nonce misuse, sign/verify, PKI, TLS model
10–15   lifecycle, side channels, XP, production, protocols, KMS
projects/  proof
```

## Next action

Open `00-threat-model-crypto/lab_00_01_assets_attackers.py`, run green, then wipe and rebuild.
