# Wireless host sim

Stub radios for MasterCoder wireless labs. No phones, NFC tags, or Wi-Fi
hardware required — golden PDUs and duty-cycle math run on the host.

| File | Role |
|------|------|
| `rf.*` | Spectrum bins, range sketch, duty cycle |
| `nfc.*` | ISO14443-ish frame buffer + APDU exchange |
| `ble.*` | Advertising / ATT attribute table sketch |
| `wifi.*` | 802.11 management frame buffer |
| `sim.h` | Reset umbrella |
