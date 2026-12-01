# Standards & references — Digital forensics

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-forensics-ethics-authorization` | **NIST SP 800-86**; **ISO/IEC 27037**; legal authority / RoE | Fail-closed gates |
| `01-chain-of-custody` | ISO/IEC 27037; **ACPO Good Practice** (industry) | Append-only + transfer |
| `02-evidence-bag-hash` | **FIPS 180-4** (SHA-256); NIST SP 800-86 | Bag digest + verify |
| `03-disk-image-formats-sketch` | NIST SP 800-86 imaging models; E01 header fields (industry) | Not a full E01 codec |
| `04-partition-table-mbr-gpt-sketch` | **UEFI / GUID Partition Table**; MBR practice | Signature + GPT fields |
| `05-filesystem-fat-dirent-sketch` | FAT filesystem concepts | Short name + cluster |
| `06-filesystem-ntfs-mft-sketch` | NTFS FILE record concepts | Header fields |
| `07-filesystem-ext-inode-sketch` | ext inode concepts | Mode/size/blocks |
| `08-timeline-super-timeline` | NIST SP 800-86 timeline analysis | MACB normalize + sort |
| `09-deleted-file-carving-sketch` | NIST SP 800-86 carving concepts | Magic/footer/size cap |
| `10-memory-process-list-sketch` | Volatility / EPROCESS-like (industry teaching) | Fixture tables only |
| `11-memory-network-connections-sketch` | Memory artifact structures (industry) | addr:port rows |
| `12-network-pcap-frame-extract` | **PCAP / libpcap**; Ethernet/IP/TCP | Synthetic frames |
| `13-browser-artifact-catalog` | Browser artifact catalogs (industry) | History/download/cookie |
| `14-log-artifact-normalize` | **NIST SP 800-61** (IR overlap); NIST SP 800-86 | Canonical LogEvent |
| `15-volatility-plugin-mental-model` | **Volatility** framework concepts (industry) | Plugin → artifact kind |
| `16-report-findings-structure` | NIST SP 800-86 / 800-61 reporting | Id, refs, confidence |
| `17-delivery-export-integrity` | ISO/IEC 27037; **RFC 3227** (high-level collection guidelines) | Manifest + seal |

Primary anchors: **NIST SP 800-86**, **NIST SP 800-61**, **RFC 3227** (high-level), **ISO/IEC 27037**, **ACPO Good Practice**, UEFI/GPT, NTFS/FAT/ext concepts, PCAP/libpcap, Volatility concepts.
