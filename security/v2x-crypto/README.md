# V2X Crypto — IEEE 1609.2 / ETSI / SCMS / C-V2X primitives (Rust)

**Defensive / correct-use only.** Implement the cryptographic suite used in
vehicle-to-everything message security: AES-128-CCM, AES-CMAC, ECIES-1609,
ECDSA P-256 + BrainpoolP256r1, implicit-cert (ECQV) reconstruct, SCMS butterfly
expansion, and China C-V2X SM2/SM3/SM4. Companion to [`../pki-v2x/`](../pki-v2x/)
(cert/SCMS structure) and [`../crypto/`](../crypto/) (general ECC).

Host-runnable (`cargo test --workspace --lib`). **FIDELITY:** algorithm round-trips
and suite ID gates — not a wire-compatible 1609.2 stack or RSU firmware.

## Ethics

**DEFENSIVE ONLY.** No V2X message forgery kits, cert compromise, PSE
deanonymization, or regional cipher crack recipes. Labs teach **correct seal /
verify / expand / reconstruct** with fail-closed gates.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/security/v2x-crypto
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Mindset](./00-v2x-crypto-mindset/) | Suite boundaries; ethics deny |
| 01 | [Suite algorithm IDs](./01-suite-algorithm-ids/) | 1609.2 / ETSI / GM algo catalogs |
| 02 | [AES-128-CCM](./02-aes128-ccm/) | Seal/open + AAD + nonce misuse |
| 03 | [AES-CMAC](./03-aes-cmac/) | Truncation-aware authenticity |
| 04 | [ECIES-1609](./04-ecies-1609/) | ECDH P-256 + HKDF + AES-CCM |
| 05 | [ECDSA P-256 1609](./05-ecdsa-p256-1609/) | Sign/verify + digest profile |
| 06 | [BrainpoolP256r1](./06-brainpool-p256r1-ecdsa/) | ETSI curve ECDSA via OpenSSL |
| 07 | [Implicit ECQV](./07-implicit-cert-ecqv/) | Reconstruct Pu = e·Qu + Pca |
| 08 | [Butterfly expansion](./08-butterfly-key-expansion/) | SCMS HKDF batch expansion |
| 09 | [SM3](./09-sm3-hash/) | GM/T hash digest |
| 10 | [SM2](./10-sm2-sign-verify/) | SM2 DSA with DistId |
| 11 | [SM4](./11-sm4-cipher/) | Block + CBC seal teaching |
| 12 | [Delivery gate](./12-delivery-v2x-crypto-gate/) | Suite selection fail-closed |

## Capstones

See [`projects/`](./projects/).

## Rules

- Prefer library primitives (`ccm`, `cmac`, `p256`, `sm2`/`sm3`/`sm4`, OpenSSL Brainpool).
- Never DIY ECC field arithmetic for production claims.
- Nonce/IV uniqueness is mandatory for CCM; reject reuse.
- Implicit-cert / butterfly labs are reconstruct/expand — not deanonymize.
- Labels: teaching ECIES profile is **NOT wire-identical** to every OEM stack.
