# 08 — Checksums / CRC / hashes

Corrupt downloads and flipped bits on flash rarely announce themselves — CRC32 and content hashes catch them before install. Using the wrong polynomial/init, or a non-crypto fingerprint where integrity-against-attacker is required, lets bad artifacts pass CI and fail only in the field.

## Mental model

CRC = residual over a polynomial (error detection). FNV-1a = fast fingerprint for tables / bucketing — not a MAC. Know which job you hired the number for.

## Diagram

```text
  CRC32 (byte-wise sketch):
    crc = INIT
    for each byte b:
      crc = table[(crc ^ b) & 0xFF] ^ (crc >> 8)   # poly family dependent
    → finalize (xorout) as required by the profile

  Classic check string "123456789" → known CRC32 vectors (profile-specific)

  FNV-1a 32:
    h = 2166136261          # offset basis
    for each byte b:
      h ^= b
      h *= 16777619         # FNV prime
```

## Labs

- `08-01` — CRC32 sketch / known vector (`lab_08_01_crc32_sketch.c`)
- `08-02` — FNV-1a hash (`lab_08_02_fnv1a_hash.c`)

```bash
make lab ID=08-01
```

Match the lab’s init/poly/xorout exactly. Do not substitute SHA when the lab asks for FNV.

## Common mistakes

Mixing CRC-32/MPEG vs Ethernet polynomials; hashing with FNV then calling it “secure”; resetting the accumulator mid-stream accidentally; endian-swapping the final CRC when the peer expects raw LE/BE differently.

## Checkpoint

1. What is the well-known CRC32 of ASCII `"123456789"` for the common Ethernet/ISO profile used in many vectors?
2. What is the 32-bit FNV-1a offset basis?
3. Why is FNV-1a unsuitable as an authenticity check against a malicious peer?
4. Where do CRC and cryptographic hashes diverge in threat model?
5. What must match between producer and consumer besides the polynomial (init, xorout, reflection)?

## Standards

- **PRIMARY:** CRC (ISO/IEC 13239 / ITU-T V.42 family); FIPS 180-4 (SHA)
- See also track [REFERENCES.md](../REFERENCES.md)
