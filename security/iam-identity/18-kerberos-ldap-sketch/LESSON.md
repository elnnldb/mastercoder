> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 18 — Kerberos + LDAP sketch

Enterprise IAM hardcore still includes **Kerberos tickets** and **LDAP group** mapping beside OAuth/OIDC. Model ticket field checks and DN→group expansion without speaking the wire protocols.

## Mental model

**TGT/service ticket** carry principal, realm, lifetime. **LDAP** groups bind subjects to roles via DN membership.

## Diagram

```text
  client ──AS-REQ──► KDC ──TGT──► client
  client ──TGS-REQ─► KDC ──service ticket──► app

  app: validate realm + not expired + service principal

  subject DN ──LDAP memberOf──► groups[] ──► RBAC roles
```

## Labs

- `18-01` — Kerberos ticket field gate
- `18-02` — LDAP group → role map

```bash
./scripts/run-lab.sh 18-01
```

## Common Mistakes

Skipping realm checks; accepting expired tickets; mapping LDAP groups case-sensitively inconsistently; replacing OIDC with Kerberos blindly on public clients.

## Checkpoint

1. What does a TGT unlock?
2. Which ticket fields must the app check?
3. How do LDAP groups connect to RBAC?
4. When is Kerberos preferred over bearer tokens?

## Standards

- **PRIMARY:** RFC 4120 (Kerberos); RFC 4511 (LDAP)
- See also track [REFERENCES.md](../REFERENCES.md)
