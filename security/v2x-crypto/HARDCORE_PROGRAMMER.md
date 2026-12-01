# Hardcore bar

- Median lab ≥40 LOC; round-trip encrypt/sign/reconstruct assertable.
- Named failures: nonce-reuse, bad-tag, wrong-curve, empty-distid, suite-mismatch.
- Capstone harness rejects CCM under reused nonce and wrong-suite selection.
