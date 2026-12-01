# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — secrets mindset
- [ ] 00-01 Secret vs key vs cert
- [ ] 00-02 Never log secrets

## 01 — secret store KV
- [ ] 01-01 Path → secret put/get
- [ ] 01-02 Versioned secret history

## 02 — lease / TTL renew
- [ ] 02-01 Lease expire gate
- [ ] 02-02 Lease renew gate

## 03 — dynamic credentials sketch
- [ ] 03-01 Issue short-lived credential
- [ ] 03-02 Revoke credential

## 04 — access policy ACL
- [ ] 04-01 Identity → path capability
- [ ] 04-02 Deny-by-default ACL check

## 05 — transit encrypt envelope
- [ ] 05-01 Encrypt request via transit key id
- [ ] 05-02 Envelope ciphertext struct

## 06 — transit sign / verify sketch
- [ ] 06-01 Sign request struct
- [ ] 06-02 Verify request / result

## 07 — HSM PKCS#11 session
- [ ] 07-01 Open + login session
- [ ] 07-02 Find key by label

## 08 — HSM key attributes
- [ ] 08-01 Sensitive flag gate
- [ ] 08-02 Extractable flag gate

## 09 — HSM wrap / unwrap
- [ ] 09-01 Wrap key to opaque blob
- [ ] 09-02 Unwrap blob to handle (no extract)

## 10 — secure element APDU sketch
- [ ] 10-01 SELECT APDU framing
- [ ] 10-02 VERIFY APDU framing

## 11 — SE key slots lifecycle
- [ ] 11-01 Generate / use slot states
- [ ] 11-02 Retire slot

## 12 — attestation evidence sketch
- [ ] 12-01 Quote / measure fields
- [ ] 12-02 Evidence completeness gate

## 13 — rotation dual-write
- [ ] 13-01 Dual-active key window
- [ ] 13-02 Seal current / verify both

## 14 — break-glass audit
- [ ] 14-01 Emergency access gate
- [ ] 14-02 Mandatory audit event

## 15 — delivery: secret zeroize
- [ ] 15-01 Zeroize-on-drop pattern
- [ ] 15-02 CI secret-scan gate sketch

## 16 — dual-reader brownout
- [ ] 16-01 Dual-write active keys
- [ ] 16-02 Stale reader / revoke
