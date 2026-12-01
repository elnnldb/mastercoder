# Security

Defensive security curricula only — no exploit development, unauthorized testing, or malware samples.

| Track | Focus | Start |
|-------|-------|-------|
| [`controls/`](./controls/) | Threat model → SDL → auth → privacy → IR *(ex-flat `security/`)* | [START_HERE](./controls/START_HERE.md) |
| [`secure-sdlc/`](./secure-sdlc/) | Requirements → gates → CI → attestation → vuln SLA | [START_HERE](./secure-sdlc/START_HERE.md) |
| [`appsec-assessment/`](./appsec-assessment/) | RoE → PTES phases → findings → report → retest | [START_HERE](./appsec-assessment/START_HERE.md) |
| [`crypto/`](./crypto/) | Correct-use crypto: KDF → AEAD → ECC → KMS | [START_HERE](./crypto/START_HERE.md) |
| [`malware-analysis/`](./malware-analysis/) | Safe triage → magic/PE/ELF → YARA-like → IR handoff | [START_HERE](./malware-analysis/START_HERE.md) |
| [`purple-team/`](./purple-team/) | Authorized purple: RoE → ATT&CK → scenarios → inject→detect → AAR | [START_HERE](./purple-team/START_HERE.md) |
| [`secrets-hsm/`](./secrets-hsm/) | Vault/KV/lease → transit → PKCS#11 → SE APDU → rotation/audit/zeroize | [START_HERE](./secrets-hsm/START_HERE.md) |
| [`pki-v2x/`](./pki-v2x/) | PKI + V2X: X.509/CRL/OCSP/CT → 1609.2/ETSI/SCMS → trust-store pin | [START_HERE](./pki-v2x/START_HERE.md) |
| [`iam-identity/`](./iam-identity/) | IAM: principals → OAuth/OIDC/JWT → FIDO → MFA → KYC → BYOD → SCIM → access review | [START_HERE](./iam-identity/START_HERE.md) |
| [`va-assessment/`](./va-assessment/) | Authorized VA: RoE → inventory → scan IR → CVSS/SLA → FP → report | [START_HERE](./va-assessment/START_HERE.md) |
| [`digital-forensics/`](./digital-forensics/) | Authorized DF: custody → hash/image → FS/timeline → memory/PCAP → report/seal | [START_HERE](./digital-forensics/START_HERE.md) |
| [`ip-ai-protection/`](./ip-ai-protection/) | IP in Age of AI: provenance → SPDX → origin/output gates → RAG ACL → TS egress → SBOM → weight ACL → release | [START_HERE](./ip-ai-protection/START_HERE.md) |
| [`sca-oss-risk/`](./sca-oss-risk/) | SCA product core: inventory → PURL → license/CVE → SBOM → policy/CI gates → ASPM/AI risk → release report | [START_HERE](./sca-oss-risk/START_HERE.md) |

Hub: [`../README.md`](../README.md)
| [`otp-captcha/`](./otp-captcha/) | HOTP/TOTP (RFC 4226/6238) + defensive CAPTCHA (SOLID) | [START_HERE](./otp-captcha/START_HERE.md) |
| [`v2x-crypto/`](./v2x-crypto/) | IEEE 1609.2 / ETSI / SCMS / C-V2X crypto suite (SOLID) | [START_HERE](./v2x-crypto/START_HERE.md) |
| [`api-oauth-jwt/`](./api-oauth-jwt/) | PKCE/PAR/RAR/DPoP → JWT HS/RS verify → mTLS bind → OWASP API gates (SOLID) | [START_HERE](./api-oauth-jwt/START_HERE.md) |
