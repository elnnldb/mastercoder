# Hardcore bar

- Median lab ≥40 LOC; golden APDU / T=1 / SWP / SPI vectors assertable.
- Named failure modes: truncated-atr, bad-lc, lrc-fail, swp-bad-len, spi-overrun, timing-violation, empty-aid, channel-oor.
- Capstone harness rejects T=1 LRC fail, SWP bad len, SPI overrun, GP SELECT empty AID.
