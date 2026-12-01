# card-channels-harness

Adversarial gates:

1. Golden CAPDU vectors encode/decode consistently.
2. T=1 LRC corruption denied (`lrc-fail`).
3. SWP claimed length past buffer denied (`bad-length`).
4. SPI RX overrun denied (`spi-overrun`).
5. GP SELECT with empty AID denied (`empty-aid`).
