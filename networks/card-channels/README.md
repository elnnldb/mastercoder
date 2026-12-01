# Card Channels / SE Formats (MasterCoder)

Defensive smart-card / Secure Element **data channel and format** façades — ISO 7816, APDU, T=0/T=1, SWP, SPI, UART, GPI, GlobalPlatform SELECT. Host-testable; no real card hardware.

| Module | Focus |
|--------|--------|
| [`00-card-channel-mindset/`](./00-card-channel-mindset/) | ISO vs SWP vs SPI vs UART vs GPI; ethics deny |
| [`01-iso7816-atr-sketch/`](./01-iso7816-atr-sketch/) | ATR historical / T0 / TD parse; truncated reject |
| [`02-iso7816-4-apdu/`](./02-iso7816-4-apdu/) | CAPDU encode/decode cases 1–4; bad Lc |
| [`03-apdu-status-words/`](./03-apdu-status-words/) | SW1SW2 catalog → Result |
| [`04-t0-byte-protocol/`](./04-t0-byte-protocol/) | T=0 procedure bytes (ACK/NULL/SW) |
| [`05-t1-block-protocol/`](./05-t1-block-protocol/) | T=1 I/R/S-block NAD PCB LEN LRC |
| [`06-swp-frame-sketch/`](./06-swp-frame-sketch/) | SWP ACT/CLT frame headers (ETSI concepts) |
| [`07-spi-se-framing/`](./07-spi-se-framing/) | SPI SE CS / opcode / len / CRC; overrun |
| [`08-uart-se-framing/`](./08-uart-se-framing/) | UART length-prefixed ATPDU; framing gates |
| [`09-gpi-bitbang-timing/`](./09-gpi-bitbang-timing/) | GPI CS + setup/hold teaching counters |
| [`10-globalplatform-select/`](./10-globalplatform-select/) | GP SELECT AID + FCI sketch |
| [`11-channel-demux/`](./11-channel-demux/) | Logical channel id from CLA |
| [`12-delivery-card-channel-gate/`](./12-delivery-card-channel-gate/) | Transport select + valid APDU gate |

See [START_HERE.md](./START_HERE.md).
