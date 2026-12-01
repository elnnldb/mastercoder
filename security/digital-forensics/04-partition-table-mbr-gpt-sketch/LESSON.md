# 04 — MBR / GPT partition sketches


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

**AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.**

## Mental model

Study each lab header (**WHY** / **HARD MODE**). Predict before you run.

## Diagram

```text
  Reader / Phone                 Tag / SE / Peer
       │                              │
       │  RF / ISO14443 / ATT         │
       │─────────────────────────────►│
       │  APDU / GATT response        │
       │◄─────────────────────────────│
```

## Labs

- `04-01` — MBR boot signature (`lab_04_01_mbr_signature`)
- `04-02` — GPT header fields (`lab_04_02_gpt_header_fields`)

```bash
make lab 04-01
# or: cargo test -p m04_partition_table_mbr_gpt_sketch --lib
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the authorized-forensics boundary (synthetic fixtures only)?

## Standards

- **PRIMARY:** UEFI / GUID Partition Table; MBR industry practice
- See also track [REFERENCES.md](../REFERENCES.md)
